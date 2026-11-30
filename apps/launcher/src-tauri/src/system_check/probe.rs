use std::collections::HashMap;
use std::ffi::OsString;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::constants::{COMPATIBLE_FLOOR, NO_LOADER_DETAIL, PROBE_ERRORS_BYTES, PROBE_FLAG, PROBE_HEADER, PROBE_POLL};
use super::{Gpu, Probe, ProbeResult};
use crate::diagnosis;
use crate::log_line;

const RESULTS: [(&str, ProbeResult); 4] =
    [("ok", ProbeResult::Ok), ("no-vulkan", ProbeResult::NoVulkan), ("no-device", ProbeResult::NoDevice), ("unsuitable", ProbeResult::Unsuitable)];

// None when it is not the probe's answer: a game older than the flag says "bad argument", one that could not start prints nothing.
pub fn parse(text: &str) -> Option<Probe> {
    let mut lines = text.lines().map(str::trim_end);
    if lines.next()? != PROBE_HEADER {
        return None;
    }
    let values: HashMap<&str, &str> = lines.filter_map(|line| line.split_once('=')).collect();
    let named = *values.get("result")?;
    let result = RESULTS.iter().find(|(name, _)| *name == named).map(|&(_, result)| result)?;
    let text = |key: &str| values.get(key).map(|v| v.to_string()).unwrap_or_default();
    let gpu = values.get("gpu").map(|name| Gpu {
        name: name.to_string(),
        vendor_id: values.get("vendor").and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()).unwrap_or(0),
        kind: text("kind"),
        api: text("api"),
        driver: text("driver"),
    });
    Some(Probe {
        result,
        detail: text("detail"),
        devices: text("devices").parse().unwrap_or(0),
        gpu,
        compatible: text("floor") == COMPATIBLE_FLOOR,
        diagnosis: values.get("diagnosis").and_then(|json| diagnosis::parse(json)),
    })
}

// The AppImage's start script puts its own folders first in XDG_DATA_DIRS, where the Vulkan loader looks for the
// computer's drivers. None: leave it unset, so the loader uses its defaults.
pub fn data_dirs_without(dirs: &str, appdir: &str) -> Option<String> {
    let kept: Vec<&str> = dirs.split(':').filter(|d| !d.is_empty() && !d.starts_with(appdir)).collect();
    (!kept.is_empty()).then(|| kept.join(":"))
}

pub fn outside_appimage(command: &mut Command) {
    let Some(appdir) = std::env::var("APPDIR").ok().filter(|d| !d.is_empty()) else {
        return;
    };
    match std::env::var("XDG_DATA_DIRS").ok().and_then(|dirs| data_dirs_without(&dirs, &appdir)) {
        Some(dirs) => command.env("XDG_DATA_DIRS", dirs),
        None => command.env_remove("XDG_DATA_DIRS"),
    };
}

pub fn run_probe(program: &Path, extra_args: &[&str], env: &[(OsString, OsString)], timeout: Duration) -> Option<Probe> {
    let mut command = Command::new(program);
    command.arg(PROBE_FLAG);
    for flag in extra_args {
        command.arg(flag);
    }
    outside_appimage(&mut command);
    command.envs(env.iter().map(|(k, v)| (k, v)));
    if let Some(dir) = program.parent() {
        command.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = match command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(child) => child,
        Err(error) => {
            log_line!("the system check did not start: {error}");
            return None;
        }
    };
    let start = Instant::now();
    let mut stderr = child.stderr.take();
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(pipe) = stderr.as_mut() {
            let _ = pipe.take(PROBE_ERRORS_BYTES).read_to_string(&mut text);
        }
        text
    });
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < timeout => std::thread::sleep(PROBE_POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                log_line!("the system check gave no answer in {}s", timeout.as_secs());
                return None;
            }
        }
    };
    let mut output = String::new();
    child.stdout.take()?.read_to_string(&mut output).ok()?;
    let errors = errors.join().unwrap_or_default();
    parse(&output).or_else(|| {
        diagnosis::loader_missing(&errors, status.code()).then(|| {
            let detail = errors.lines().next().unwrap_or(NO_LOADER_DETAIL).to_string();
            log_line!("the system check could not start: {detail}");
            Probe { result: ProbeResult::NoVulkan, detail: detail.clone(), devices: 0, gpu: None, compatible: false, diagnosis: Some(diagnosis::no_loader(&detail)) }
        })
    })
}
