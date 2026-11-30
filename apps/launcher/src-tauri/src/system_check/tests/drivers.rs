use crate::system_check::*;

#[test]
fn each_maker_has_its_own_driver_page() {
    assert_eq!(vendor(0x10de), Vendor::Nvidia);
    assert_eq!(vendor(0x1002), Vendor::Amd);
    assert_eq!(vendor(0x8086), Vendor::Intel);
    assert_eq!(vendor(0x10005), Vendor::Other);
    assert_eq!(vendor(0), Vendor::Other);
    for maker in [Vendor::Nvidia, Vendor::Amd, Vendor::Intel] {
        let page = tauri::Url::parse(driver_page(maker).unwrap()).unwrap();
        assert_eq!(page.scheme(), "https");
    }
    assert!(driver_page(Vendor::Nvidia).unwrap().contains("nvidia.com"));
    assert!(driver_page(Vendor::Amd).unwrap().contains("amd.com"));
    assert!(driver_page(Vendor::Intel).unwrap().contains("intel.com"));
    assert_eq!(driver_page(Vendor::Other), None);
}
