use crate::{Capabilities, Error};
pub const UNIX_URL: &str = "orion://localhost/";
pub const WINDOWS_URL: &str = "http://orion.localhost/";
pub const MAX_PER_SECOND: u8 = 8;
pub fn trusted_url(url: &str) -> bool {
    url == if cfg!(target_os="windows") { WINDOWS_URL } else { UNIX_URL }
}
#[derive(Default)]
pub struct Gate { second: u64, used: u8 }
impl Gate {
    pub fn invoke(&mut self, url: &str, body: &str, second: u64) -> Result<&'static str, Error> {
        if second < self.second { return Err(Error::Denied); }
        if second > self.second { self.second = second; self.used = 0; }
        if self.used >= MAX_PER_SECOND { return Err(Error::Denied); }
        self.used += 1;
        if !trusted_url(url) { return Err(Error::Denied); }
        Capabilities::read_only().dispatch(body)
    }
}
