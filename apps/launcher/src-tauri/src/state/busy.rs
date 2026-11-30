use std::sync::atomic::{AtomicBool, Ordering};

use super::AppState;
use crate::failure::{Failure, Result};

pub struct BusyGuard<'a>(&'a AtomicBool);

impl AppState {
    pub fn begin(&self) -> Result<BusyGuard<'_>> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err(Failure::busy());
        }
        self.cancel.store(false, Ordering::SeqCst);
        Ok(BusyGuard(&self.busy))
    }
}

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
