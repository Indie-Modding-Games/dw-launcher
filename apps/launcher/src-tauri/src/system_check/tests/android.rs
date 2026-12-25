use crate::diagnosis::Meanwhile;
use crate::graphics_preset::RawDevice;
use crate::system_check::*;

const fn encoded(major: u32, minor: u32) -> u32 {
    (major << 22) | (minor << 12)
}

fn phone(renderer: &str, gl_version: &str) -> RawDevice {
    RawDevice { renderer: renderer.into(), vendor: "Qualcomm".into(), gl_version: gl_version.into(), model: "Phone 1".into(), hardware: "qcom".into(), ..RawDevice::default() }
}

#[test]
fn a_declared_vulkan_only_refuses_what_no_version_of_the_game_takes() {
    assert_eq!(vulkan_parts(encoded(1, 3)), (1, 3));
    for minor in [2, 3, 4] {
        let check = check_declared_vulkan(encoded(1, minor), None);
        assert_eq!((check.graphics, check.reason), (Graphics::Hardware, None), "1.{minor}");
        assert!(check.advice.is_empty());
    }
    let old = check_declared_vulkan(encoded(1, 1), None);
    assert_eq!((old.graphics, old.reason), (Graphics::Blocked, Some(ProbeResult::Unsuitable)));
    assert_eq!(old.detail, "Vulkan 1.1");
    let none = check_declared_vulkan(0, None);
    assert_eq!((none.graphics, none.reason), (Graphics::Blocked, Some(ProbeResult::NoVulkan)));
    assert_eq!(none.meanwhile, Some(Meanwhile::Nothing));
}

#[test]
fn a_phone_refused_by_what_it_declares_is_named_with_its_driver() {
    let device = phone("Adreno (TM) 725", "OpenGL ES 3.2 V@0615.65 (GIT@1234)");
    let check = check_declared_vulkan(encoded(1, 1), Some(&device));
    let gpu = check.gpu.as_ref().unwrap();
    assert_eq!(gpu.api, "1.1");
    assert!(gpu.driver.contains("0615.65"));
    let advice = &check.advice[0];
    assert_eq!((advice.code.as_str(), advice.fix.as_str()), ("vulkan-too-old", "unknown"), "only the engine knows the GPU's families");
    assert_eq!(advice.params["required"], "1.2");
    assert!(advice.links.is_empty());
    assert!(check.report.contains("Phone 1 (qcom)") && check.report.contains("0615.65"), "{}", check.report);
    assert!(check_declared_vulkan(encoded(1, 4), Some(&RawDevice::default())).gpu.is_none(), "no name from the driver");
}

#[cfg(unix)]
mod asked {
    use super::*;
    use crate::store::Game;
    use std::path::Path;

    const OLD_DRIVER: &str = r#"dwe-check-system 1
result=unsuitable
detail=Vulkan 1.1
devices=1
floor=1.3
gpu=Adreno (TM) 725
vendor=0x5143
kind=integrated
api=1.1.128
driver=Qualcomm 512.615.35
diagnosis={"os":"android","version":1,"gpus":[{"name":"Adreno (TM) 725","api":"1.1.128","driver":"Qualcomm","driverVersion":"512.615.35","kind":"integrated"}],"reasons":[{"code":"vulkan-too-old","severity":"blocker","fix":"FIX","gpu":0,"params":{"gpu":"Adreno (TM) 725","api":"1.1","required":"1.2","vendor":"other"}}]}
"#;

    fn game(dir: &Path) -> Game {
        Game { dir: dir.into(), version: "dev".into(), commit: String::new(), extractor_version: None }
    }

    fn ask(answer: &str) -> Option<GraphicsCheck> {
        let folder = tempfile::tempdir().unwrap();
        let probe = folder.path().join("libdwe-probe.so");
        crate::test_programs::write_script(&probe, &format!("#!/bin/sh\ncat <<'END'\n{answer}\nEND\n"));
        check_phone(&probe, &game(folder.path()), false, Some(&phone("Adreno (TM) 725", "OpenGL ES 3.2 V@0615.65")))
    }

    #[test]
    fn the_engine_s_answer_tells_an_old_driver_from_a_gpu_that_cannot() {
        let old = ask(&OLD_DRIVER.replace("FIX", "driver")).unwrap();
        assert_eq!(old.graphics, Graphics::Blocked);
        assert_eq!(old.advice[0].steps, ["android-update", "android-no-update"]);
        assert_eq!(old.gpu.as_ref().unwrap().driver, "Qualcomm 512.615.35");
        assert!(old.report.contains("512.615.35"), "{}", old.report);
        assert!(old.env.is_empty(), "no software driver on a phone");
        let hardware = ask(&OLD_DRIVER.replace("FIX", "hardware")).unwrap();
        assert_eq!(hardware.advice[0].steps, ["android-other-device"]);
    }

    #[test]
    fn a_good_phone_has_nothing_to_read() {
        let check = ask("dwe-check-system 1\nresult=ok\ndetail=\ndevices=1\nfloor=1.3\ngpu=Mali-G710\nvendor=0x13b5\nkind=integrated\napi=1.3.0\ndriver=ARM 38\n").unwrap();
        assert_eq!(check.graphics, Graphics::Hardware);
        assert!(check.advice.is_empty() && check.report.is_empty());
    }

    #[test]
    fn without_an_answer_the_declared_vulkan_decides() {
        assert!(ask("bad argument '--check-system'").is_none());
        let folder = tempfile::tempdir().unwrap();
        assert!(check_phone(&folder.path().join("libdwe-probe.so"), &game(folder.path()), false, None).is_none(), "a package without the probe");
    }
}
