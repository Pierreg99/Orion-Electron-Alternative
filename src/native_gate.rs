use crate::{Capabilities, Error, MAX_REQUEST_BYTES};
use std::sync::atomic::{AtomicU8, Ordering};
pub const UNIX_URL: &str = "orion://localhost/";
pub const WINDOWS_URL: &str = "http://orion.localhost/";
pub const MAX_PER_SECOND: u8 = 8;
pub fn trusted_url(url: &str) -> bool {
    url == if cfg!(target_os="windows") { WINDOWS_URL } else { UNIX_URL }
}
/// Wry 0.54 WebView2 reverts its HTTP workaround before resource resolution.
/// Resource handlers and renderer IPC/navigation deliberately have separate policies.
pub fn trusted_resource(url: &str, is_get: bool) -> bool {
    is_get && url == UNIX_URL
}
#[derive(Default)]
pub struct Gate { second: u64, used: u8 }
impl Gate {
    pub fn admit(&mut self, url: &str, body: &str, second: u64) -> Result<(), Error> {
        if second < self.second { return Err(Error::Denied); }
        if second > self.second { self.second = second; self.used = 0; }
        if self.used >= MAX_PER_SECOND { return Err(Error::Denied); }
        self.used += 1;
        if !trusted_url(url) { return Err(Error::Denied); }
        if body.len() > MAX_REQUEST_BYTES { return Err(Error::Oversize); }
        Ok(())
    }
    pub fn invoke(&mut self, url: &str, body: &str, second: u64) -> Result<&'static str, Error> {
        self.admit(url, body, second)?;
        Capabilities::read_only().dispatch(body)
    }
}

/// One-shot, fixed-slot event admission. No renderer-controlled allocation.
/// Each signal can enter the native event loop at most once per view.
#[derive(Default)]
pub struct EventBudget { seen: AtomicU8 }
impl EventBudget {
    pub fn claim(&self, slot: u8) -> bool {
        if slot >= 8 { return false; }
        let bit = 1u8 << slot;
        self.seen.fetch_or(bit, Ordering::AcqRel) & bit == 0
    }
}
