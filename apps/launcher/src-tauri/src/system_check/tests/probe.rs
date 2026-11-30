use std::time::{Duration, Instant};

use super::{probe, NVIDIA};
use crate::system_check::*;

#[test]
fn the_probe_output_is_read() {
    let p = probe(NVIDIA);
    assert_eq!(p.result, ProbeResult::Ok);
    assert_eq!(p.devices, 2);
    let gpu = p.gpu.unwrap();
    assert_eq!((gpu.name.as_str(), gpu.vendor_id, gpu.kind.as_str()), ("NVIDIA GeForce RTX 2060", 0x10de, "discrete"));
    assert_eq!((gpu.api.as_str(), gpu.driver.as_str()), ("1.4.329", "NVIDIA 595.99.02"));

    let none = probe("dwe-check-system 1\r\nresult=no-vulkan\r\ndetail=windowing_extensions_not_present\r\ndevices=0\r\n");
    assert_eq!(none.result, ProbeResult::NoVulkan);
    assert_eq!(none.detail, "windowing_extensions_not_present");
    assert!(none.gpu.is_none());

    let old = probe("dwe-check-system 1\nresult=unsuitable\ndetail=x=y\ndevices=1\ngpu=Old\nvendor=0x8086\nkind=integrated\napi=1.2.0\ndriver=0x1\n");
    assert_eq!(old.detail, "x=y");
    assert_eq!(old.gpu.unwrap().vendor_id, 0x8086);
    assert!(!old.compatible, "an older game prints no floor");

    let compatible = probe("dwe-check-system 1\nresult=ok\ndetail=no 1.3\ndevices=1\nfloor=1.2\ngpu=Old\nvendor=0x1002\nkind=discrete\napi=1.2.170\ndriver=AMD\n");
    assert!(compatible.compatible);
    assert!(!probe(NVIDIA).compatible);
}

#[test]
fn anything_else_is_no_answer() {
    assert!(parse("").is_none());
    assert!(parse("bad argument '--check-system'; usage: dwe-game ...").is_none());
    assert!(parse("dwe-check-system 2\nresult=ok\n").is_none());
    assert!(parse("dwe-check-system 1\ndevices=1\n").is_none());
    assert!(parse("dwe-check-system 1\nresult=maybe\n").is_none());
}

#[test]
fn the_appimage_folders_are_left_out_of_the_driver_search() {
    assert_eq!(data_dirs_without("/tmp/.mount_x/usr/share:/usr/share:/usr/local/share", "/tmp/.mount_x").as_deref(), Some("/usr/share:/usr/local/share"));
    assert_eq!(data_dirs_without("/tmp/.mount_x/usr/share:", "/tmp/.mount_x"), None);
    assert_eq!(data_dirs_without("/usr/share", "/tmp/.mount_x").as_deref(), Some("/usr/share"));
}

#[cfg(unix)]
#[test]
fn a_probe_that_hangs_or_says_nothing_is_no_answer() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, body: &str| {
        let path = dir.path().join(name);
        crate::test_programs::write_script(&path, &format!("#!/bin/sh\n{body}\n"));
        path
    };
    let answers = write("answers", &format!("[ \"$1\" = --check-system ] && printf '{}' \"$VK_DRIVER_FILES\"", "dwe-check-system 1\\nresult=ok\\ndetail=%s\\ndevices=1\\n"));
    let env = vec![("VK_DRIVER_FILES".into(), "/x.json".into())];
    assert_eq!(run_probe(&answers, &[], &env, PROBE_TIMEOUT).unwrap().detail, "/x.json");
    let silent = write("silent", "echo \"bad argument '$1'\" >&2; exit 1");
    assert!(run_probe(&silent, &[], &[], PROBE_TIMEOUT).is_none());
    let hangs = write("hangs", "exec sleep 30");
    let start = Instant::now();
    assert!(run_probe(&hangs, &[], &[], Duration::from_millis(300)).is_none());
    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(run_probe(&dir.path().join("missing"), &[], &[], PROBE_TIMEOUT).is_none());
}
