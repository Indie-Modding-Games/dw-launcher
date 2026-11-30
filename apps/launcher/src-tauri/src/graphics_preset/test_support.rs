use super::RawScreen;

pub fn screen(width: u32, height: u32, dp: u32, foldable: bool) -> RawScreen {
    RawScreen { width_px: width, height_px: height, density_dpi: 420, smallest_width_dp: dp, refresh_hz: 120.0, foldable }
}

pub fn inner() -> RawScreen {
    screen(2208, 1840, 701, true)
}

pub fn outer() -> RawScreen {
    screen(1080, 2092, 411, true)
}

pub fn tablet() -> RawScreen {
    screen(2560, 1600, 800, false)
}
