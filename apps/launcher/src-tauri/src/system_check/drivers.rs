use super::constants::{AMD_DRIVERS, AMD_VENDOR_IDS, INTEL_DRIVERS, INTEL_VENDOR_ID, NVIDIA_DRIVERS, NVIDIA_VENDOR_ID};
use super::Vendor;

const MAKERS: [(Vendor, &[u32], &str); 3] = [
    (Vendor::Nvidia, &[NVIDIA_VENDOR_ID], NVIDIA_DRIVERS),
    (Vendor::Amd, &AMD_VENDOR_IDS, AMD_DRIVERS),
    (Vendor::Intel, &[INTEL_VENDOR_ID], INTEL_DRIVERS),
];

pub fn vendor(id: u32) -> Vendor {
    MAKERS.iter().find(|(_, ids, _)| ids.contains(&id)).map_or(Vendor::Other, |&(vendor, _, _)| vendor)
}

// Only the makers' own pages are opened, never a page an add-on or a release names.
pub fn driver_page(vendor: Vendor) -> Option<&'static str> {
    MAKERS.iter().find(|(maker, _, _)| *maker == vendor).map(|&(_, _, page)| page)
}
