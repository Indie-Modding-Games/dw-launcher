use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::constants::{COMPATIBLE_FLOOR, NO_LOADER_DETAIL, PROBE_FLAG, PROBE_HEADER};
use super::{Gpu, Probe, ProbeResult};
use crate::diagnosis;
use crate::program_answer::{self, Answer, Unanswered};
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
    let args: Vec<&str> = std::iter::once(PROBE_FLAG).chain(extra_args.iter().copied()).collect();
    let mut command = program_answer::command(program, &args);
    command.envs(env.iter().map(|(k, v)| (k, v)));
    let Answer { status, output, errors } = match program_answer::ask(command, timeout) {
        Ok(answer) => answer,
        Err(Unanswered::NotStarted(error)) => {
            log_line!("the system check did not start: {error}");
            return None;
        }
        Err(Unanswered::TimedOut) => {
            log_line!("the system check gave no answer in {}s", timeout.as_secs());
            return None;
        }
    };
    parse(&output).or_else(|| {
        diagnosis::loader_missing(&errors, status.code()).then(|| {
            let detail = errors.lines().next().unwrap_or(NO_LOADER_DETAIL).to_string();
            log_line!("the system check could not start: {detail}");
            Probe { result: ProbeResult::NoVulkan, detail: detail.clone(), devices: 0, gpu: None, compatible: false, diagnosis: Some(diagnosis::no_loader(&detail)) }
        })
    })
}
