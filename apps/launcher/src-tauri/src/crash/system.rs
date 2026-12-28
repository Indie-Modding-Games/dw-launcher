//! What the system itself wrote down about the end of the game or of the computer.

use super::Ending;

#[cfg(windows)]
const GAME_PROGRAM: &str = "dwe-game.exe";

fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

pub fn started_again_since(moment: i64) -> bool {
    uptime().is_some_and(|seconds| now() - seconds > moment)
}

#[cfg(target_os = "linux")]
fn uptime() -> Option<i64> {
    let text = std::fs::read_to_string("/proc/uptime").ok()?;
    text.split('.').next()?.parse().ok()
}

#[cfg(windows)]
fn uptime() -> Option<i64> {
    let milliseconds = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    i64::try_from(milliseconds / 1000).ok()
}

#[cfg(not(any(target_os = "linux", windows)))]
fn uptime() -> Option<i64> {
    None
}

#[cfg(unix)]
pub fn is_running(pid: u32) -> bool {
    i32::try_from(pid).is_ok_and(|pid| pid > 0 && unsafe { libc::kill(pid, 0) } == 0)
}

#[cfg(windows)]
pub fn is_running(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return false;
    }
    unsafe { CloseHandle(process) };
    true
}

// ---- Linux: the journal of the start before this one ------------------------------------------------

#[cfg(target_os = "linux")]
pub fn unclean_end(_since: i64) -> Option<Ending> {
    let last = journal(&["-n", "5"])?;
    let kernel = journal(&["-k", "-n", "400"]).unwrap_or_default();
    linux_end(&last, &kernel)
}

#[cfg(target_os = "linux")]
fn journal(args: &[&str]) -> Option<String> {
    let mut command = std::process::Command::new("journalctl");
    command.args(["-b", "-1", "-q", "--no-pager", "-o", "cat"]).args(args);
    crate::system_check::outside_appimage(&mut command);
    let output = command.output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    (output.status.success() && !text.trim().is_empty()).then_some(text)
}

/// None after a shutdown in order: the journal says goodbye.
#[cfg(any(target_os = "linux", test))]
pub(super) fn linux_end(last: &str, kernel: &str) -> Option<Ending> {
    if last.contains("Journal stopped") {
        return None;
    }
    // Only the lines about the card and the hardware: the rest names the player's devices and networks.
    const ABOUT: [&str; 8] = ["nvrm", "nvidia", "amdgpu", "i915", "[drm", "mce:", "hardware error", "thermal"];
    const TROUBLE: [&str; 7] = ["xid", "error", "fail", "timeout", "reset", "hang", "critical"];
    let has = |line: &str, words: &[&str]| words.iter().any(|word| line.contains(word));
    let trouble: Vec<&str> = kernel.lines().filter(|line| has(&line.to_lowercase(), &ABOUT) && has(&line.to_lowercase(), &TROUBLE)).collect();
    // What a card says when it fails; the other lines also come in a normal start.
    const FAILURE: [&str; 6] = ["xid", "gpu hang", "gpu reset", "ring", "hardware error", "critical temperature"];
    let cause = trouble.iter().rev().find(|line| has(&line.to_lowercase(), &FAILURE)).map(|line| line.trim().to_string()).unwrap_or_default();
    let system = trouble[trouble.len().saturating_sub(30)..].join("\n");
    Some(Ending { reason: "no-shutdown".into(), exit: String::new(), cause, system })
}

// ---- Windows: the event log --------------------------------------------------------------------------

#[cfg(any(windows, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Event {
    pub id: u32,
    pub provider: String,
    pub time: String,
    /// (name, value); the older kind of event has no names.
    pub data: Vec<(String, String)>,
}

#[cfg(any(windows, test))]
fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let rest = &text[text.find(start)? + start.len()..];
    Some(&rest[..rest.find(end)?])
}

// Windows quotes attributes with ' and other tools with ".
#[cfg(any(windows, test))]
fn attribute(tag: &str, name: &str) -> String {
    ['\'', '"'].iter().find_map(|quote| between(tag, &format!("{name}={quote}"), &quote.to_string())).unwrap_or_default().to_string()
}

#[cfg(any(windows, test))]
fn unescaped(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// The events of `wevtutil qe /f:xml`: one <Event> after another, with no element around them.
#[cfg(any(windows, test))]
pub(super) fn events(xml: &str) -> Vec<Event> {
    let one = |text: &str| {
        let id = between(text, "<EventID", "</EventID>")?;
        let data = text.split("<Data").skip(1).filter_map(|part| {
            let (tag, rest) = part.split_once('>')?;
            let value = if tag.ends_with('/') { "" } else { rest.split("</Data>").next()? };
            Some((attribute(tag, "Name"), unescaped(value.trim())))
        });
        Some(Event {
            id: id.rsplit('>').next()?.trim().parse().ok()?,
            provider: attribute(between(text, "<Provider", ">")?, "Name"),
            time: attribute(between(text, "<TimeCreated", ">")?, "SystemTime"),
            data: data.collect(),
        })
    };
    xml.split("<Event ").skip(1).filter_map(one).collect()
}

#[cfg(any(windows, test))]
impl Event {
    fn value(&self, name: &str) -> &str {
        self.data.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str()).unwrap_or_default()
    }

    fn line(&self) -> String {
        let data = self.data.iter().filter(|(_, value)| !value.is_empty());
        let data: Vec<String> = data.map(|(name, value)| if name.is_empty() { value.clone() } else { format!("{name}={value}") }).collect();
        format!("{} {} {}: {}", self.time, self.provider, self.id, data.join(", "))
    }
}

#[cfg(any(windows, test))]
const KERNEL_POWER: &str = "Microsoft-Windows-Kernel-Power";
#[cfg(any(windows, test))]
const BLUE_SCREEN: &str = "Microsoft-Windows-WER-SystemErrorReporting";
#[cfg(any(windows, test))]
const HARDWARE: &str = "Microsoft-Windows-WHEA-Logger";
#[cfg(any(windows, test))]
const DISPLAY: &str = "Display";

/// None when Windows shut down in order: event 41 is written only after a start without a shutdown before it.
#[cfg(any(windows, test))]
pub(super) fn windows_end(events: &[Event]) -> Option<Ending> {
    let from = |provider: &str, id: Option<u32>| events.iter().find(|event| event.provider == provider && id.is_none_or(|id| event.id == id));
    let power = from(KERNEL_POWER, Some(41));
    let blue = from(BLUE_SCREEN, Some(1001));
    if power.is_none() && blue.is_none() {
        return None;
    }
    let from_power = power.and_then(|event| event.value("BugcheckCode").parse::<u32>().ok()).filter(|code| *code != 0);
    let from_blue = || blue.and_then(|event| event.data.iter().find_map(|(_, value)| u32::from_str_radix(value.strip_prefix("0x")?.split_whitespace().next()?, 16).ok()));
    let stop = from_power.or_else(from_blue);
    let display = from(DISPLAY, None);
    let hardware = from(HARDWARE, None);
    let (reason, exit) = match stop {
        Some(code) => ("blue-screen", format!("0x{code:08X}")),
        None if hardware.is_some() => ("hardware-error", String::new()),
        None => ("power-loss", String::new()),
    };
    let cause = match (display, hardware) {
        (Some(event), _) => format!("the display driver stopped answering: {}", event.data.iter().map(|(_, value)| value.as_str()).find(|value| !value.is_empty()).unwrap_or_default()),
        (None, Some(event)) => format!("hardware error {}: {}", event.id, event.value("ErrorSource")),
        (None, None) => String::new(),
    };
    let system = events.iter().map(Event::line).collect::<Vec<_>>().join("\n");
    Some(Ending { reason: reason.into(), exit, cause: cause.trim().into(), system })
}

/// "Application Error" 1000: program, its version, its date, module, its version, its date, exception, offset.
#[cfg(any(windows, test))]
pub(super) fn module_in(events: &[Event], program: &str) -> Option<String> {
    let event = events.iter().find(|event| event.data.first().is_some_and(|(_, value)| value.eq_ignore_ascii_case(program)))?;
    let value = |index: usize| event.data.get(index).map(|(_, value)| value.as_str()).unwrap_or_default();
    let offset = value(7).trim_start_matches("0x").trim_start_matches('0');
    (!value(3).is_empty()).then(|| format!("{}+0x{offset} {}", value(3), value(4)))
}

#[cfg(windows)]
fn query(log: &str, which: &str, seconds: i64, count: u32) -> Vec<Event> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let filter = format!("*[System[({which}) and TimeCreated[timediff(@SystemTime) <= {}]]]", seconds.max(0) * 1000);
    let mut command = std::process::Command::new("wevtutil");
    command.args(["qe", log, &format!("/q:{filter}"), "/f:xml", "/rd:true", &format!("/c:{count}")]).creation_flags(CREATE_NO_WINDOW);
    command.output().map(|output| events(&String::from_utf8_lossy(&output.stdout))).unwrap_or_default()
}

#[cfg(windows)]
pub fn unclean_end(since: i64) -> Option<Ending> {
    let providers = [KERNEL_POWER, BLUE_SCREEN, HARDWARE, DISPLAY].map(|name| format!("Provider[@Name='{name}']")).join(" or ");
    let mut found = query("System", &format!("({providers}) and (Level=1 or Level=2 or Level=3)"), now() - since, 20);
    found.reverse();
    windows_end(&found)
}

#[cfg(not(any(target_os = "linux", windows)))]
pub fn unclean_end(_since: i64) -> Option<Ending> {
    None
}

#[cfg(windows)]
pub fn faulting_module(seconds: i64) -> Option<String> {
    const WRITTEN_AFTER: std::time::Duration = std::time::Duration::from_secs(3);
    std::thread::sleep(WRITTEN_AFTER);
    module_in(&query("Application", "Provider[@Name='Application Error'] and EventID=1000", seconds + 30, 5), GAME_PROGRAM)
}

#[cfg(not(windows))]
pub fn faulting_module(_seconds: i64) -> Option<String> {
    None
}
