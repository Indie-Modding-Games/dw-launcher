use std::fs;
use std::path::Path;

use super::system::{events, linux_end, module_in, windows_end};
use super::*;

fn session() -> Session {
    Session { game: "0.9.0".into(), os: "Linux".into(), gpu: "Card".into(), driver: "1.2".into(), pid: 0, started: 100 }
}

fn write(data: &Path, name: &str, text: &str) {
    fs::create_dir_all(logs_folder(data)).unwrap();
    fs::write(logs_folder(data).join(name), text).unwrap();
}

fn crash() -> Ending {
    Ending { reason: "crash".into(), exit: "signal 11".into(), ..Ending::default() }
}

#[test]
fn a_report_says_where_and_why_without_saying_who() {
    let data = tempfile::tempdir().unwrap();
    let game = data.path().join("content").display().to_string();
    write(data.path(), "game.log", &format!("reading {game}\nsaves in /home/maria/games\n[error] render: the queue stopped\nbye\0\0\n"));
    write(data.path(), "black-box.log", "10:00:00 map=twna01 fps=60\n10:00:05 map=tunn08_3 fps=58\n");
    let report = report(data.path(), &session(), Kind::Exit, crash(), "00ff", 90);
    assert_eq!((report.place.as_str(), report.cause.as_str()), ("tunn08_3", "render: the queue stopped"));
    assert_eq!(report.log, "reading <data>/content\nsaves in /home/<user>/games\n[error] render: the queue stopped\nbye");
    assert!(report.system.ends_with("fps=58"));
    assert_eq!((report.game.as_str(), report.gpu.as_str(), report.seconds), ("0.9.0", "Card", 90));
    assert_eq!(report.code.len(), 4);
}

#[test]
fn the_names_in_home_folders_are_hidden() {
    let clean = |text: &str| scrub::scrub(text, Path::new("/data/dwe"));
    assert_eq!(clean(r"C:\Users\Maria Paz\AppData\x"), r"C:\Users\<user>\AppData\x");
    assert_eq!(clean("C:/Users/maria/x and /home/ana"), "C:/Users/<user>/x and /home/<user>");
    assert_eq!(clean("/home/ana is full"), "/home/<user> is full");
    assert_eq!(clean("/data/dwe/logs"), "<data>/logs");
}

#[test]
fn reports_wait_until_they_are_sent_and_only_the_last_ones_stay() {
    let data = tempfile::tempdir().unwrap();
    write(data.path(), "game.log", "the log\n");
    let mut first = Report { code: "A000".into(), ..report(data.path(), &session(), Kind::Exit, crash(), "00ff", 90) };
    record(data.path(), &first);
    first.cause = "driver.dll+0x10".into();
    record(data.path(), &first);
    let waiting = pending(data.path());
    assert_eq!(waiting.iter().map(|(_, report)| report).collect::<Vec<_>>(), [&first]);
    assert_eq!(fs::read_to_string(waiting[0].0.join("game.log")).unwrap(), "the log\n");
    folder::mark_sent(&waiting[0].0);
    assert!(pending(data.path()).is_empty());
    for number in 0..12 {
        let code = format!("AA{:02}", number);
        record(data.path(), &Report { code, ..first.clone() });
    }
    assert_eq!(pending(data.path()).len(), 10);
}

#[test]
fn a_session_without_a_restart_is_no_failure() {
    let data = tempfile::tempdir().unwrap();
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let running = Session { started: now, pid: std::process::id(), ..session() };
    running.begin(data.path());
    assert_eq!(recover(data.path(), "00ff"), None);
    assert_eq!(Session::left(data.path()), Some(running.clone()), "the game still runs");
    Session { pid: 0, ..running }.begin(data.path());
    assert_eq!(recover(data.path(), "00ff"), None);
    assert_eq!(Session::left(data.path()), None);
}

#[cfg(unix)]
#[test]
fn a_game_closed_from_outside_is_no_crash() {
    use std::os::unix::process::ExitStatusExt;
    let ended = |raw: i32| ending(ExitStatus::from_raw(raw), None);
    assert_eq!(ended(15), None);
    assert_eq!(ended(11), Some(crash()));
    assert_eq!(ended(1 << 8).unwrap().exit, "1");
    assert_eq!(ending(ExitStatus::from_raw(113 << 8), Some(ExitReason::DeviceLost)).unwrap().reason, "device-lost");
}

#[test]
fn linux_tells_a_shutdown_from_a_power_cut() {
    assert_eq!(linux_end("Sending SIGTERM to remaining processes...\nJournal stopped", ""), None);
    let kernel = "usb 1-2: Product: Maria's phone\nnvidia-gpu 0000:0b:00.3: i2c timeout error e0000000\nNVRM: Xid (PCI:0000:0b:00): 79, GPU has fallen off the bus.";
    let end = linux_end("a line of any program", kernel).unwrap();
    assert_eq!(end.reason, "no-shutdown");
    assert!(end.cause.starts_with("NVRM: Xid"));
    assert!(!end.system.contains("Maria"));
}

// The shape of `wevtutil qe /f:xml`, one event a line.
const POWER: &str = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System><Provider Name='Microsoft-Windows-Kernel-Power' Guid='{331c3b3a}'/><EventID>41</EventID><Version>8</Version><Level>1</Level><TimeCreated SystemTime='2026-12-28T20:11:02.1234567Z'/><EventRecordID>9</EventRecordID></System><EventData><Data Name='BugcheckCode'>CODE</Data><Data Name='BugcheckParameter1'>0x0</Data><Data Name='SleepInProgress'>0</Data></EventData></Event>";
const DISPLAY: &str = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System><Provider Name='Display'/><EventID Qualifiers='0'>4101</EventID><Level>3</Level><TimeCreated SystemTime='2026-12-28T20:10:50.0Z'/></System><EventData><Data>amdwddmg</Data><Data></Data><Binary>00</Binary></EventData></Event>";
const BLUE: &str = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System><Provider Name='Microsoft-Windows-WER-SystemErrorReporting' Guid='{abce23e7}' EventSourceName='BugCheck'/><EventID Qualifiers='16384'>1001</EventID><Level>2</Level><TimeCreated SystemTime='2026-12-28T20:11:09.0Z'/></System><EventData><Data Name='param1'>0x00000116 (0xffff, 0x0)</Data><Data Name='param2'>C:\\WINDOWS\\MEMORY.DMP</Data></EventData></Event>";
const FAULT: &str = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System><Provider Name='Application Error'/><EventID Qualifiers='0'>1000</EventID><Level>2</Level><TimeCreated SystemTime='2026-12-28T20:10:50.0Z'/></System><EventData><Data>dwe-game.exe</Data><Data>0.9.0.0</Data><Data>676f0000</Data><Data>amdvlk64.dll</Data><Data>2.0.302.0</Data><Data>66f00000</Data><Data>c0000005</Data><Data>00000000003a51f2</Data><Data>0x1a2c</Data></EventData></Event>";

#[test]
fn windows_says_how_the_computer_ended() {
    let power = windows_end(&events(&POWER.replace("CODE", "0"))).unwrap();
    assert_eq!((power.reason.as_str(), power.exit.as_str()), ("power-loss", ""));
    let blue = windows_end(&events(&format!("{DISPLAY}\n{}", POWER.replace("CODE", "278")))).unwrap();
    assert_eq!((blue.reason.as_str(), blue.exit.as_str()), ("blue-screen", "0x00000116"));
    assert_eq!(blue.cause, "the display driver stopped answering: amdwddmg");
    assert!(blue.system.contains("2026-12-28T20:10:50.0Z Display 4101: amdwddmg"));
    assert_eq!(windows_end(&events(BLUE)).unwrap().exit, "0x00000116");
    assert_eq!(windows_end(&events(DISPLAY)), None, "the computer shut down in order");
    assert_eq!(windows_end(&events("")), None);
}

#[test]
fn windows_names_the_module_that_failed() {
    assert_eq!(module_in(&events(FAULT), "dwe-game.exe").unwrap(), "amdvlk64.dll+0x3a51f2 2.0.302.0");
    assert_eq!(module_in(&events(FAULT), "other.exe"), None);
}
