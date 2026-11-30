use std::path::Path;

use super::constants::{FREE_BYTES_ENV, INSTALL_BYTES, PLAY_BYTES};
use super::Space;

pub fn free_bytes(folder: &Path) -> Option<u64> {
    if let Some(bytes) = std::env::var(FREE_BYTES_ENV).ok().and_then(|v| v.parse().ok()) {
        return Some(bytes);
    }
    let existing = folder.ancestors().find(|p| p.is_dir())?;
    free_bytes_at(existing)
}

#[cfg(unix)]
fn free_bytes_at(folder: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: a valid C string and a statvfs the call fills in.
    if unsafe { libc::statvfs(path.as_ptr(), &mut stats) } != 0 {
        return None;
    }
    Some((stats.f_bavail as u64).saturating_mul(stats.f_frsize as u64))
}

#[cfg(windows)]
fn free_bytes_at(folder: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = folder.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut available = 0u64;
    // SAFETY: a nul-terminated path and a u64 the call fills in; the other outputs may be null.
    let done = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(wide.as_ptr(), &mut available, std::ptr::null_mut(), std::ptr::null_mut())
    };
    (done != 0).then_some(available)
}

// None when the system did not say: then nothing is refused.
pub fn enough(free: Option<u64>, needed: u64) -> bool {
    free.is_none_or(|free| free >= needed)
}

pub fn space(folder: &Path, free: Option<u64>) -> Space {
    Space {
        folder: folder.display().to_string(),
        free,
        install_needed: INSTALL_BYTES,
        play_needed: PLAY_BYTES,
        install_ok: enough(free, INSTALL_BYTES),
        play_ok: enough(free, PLAY_BYTES),
    }
}
