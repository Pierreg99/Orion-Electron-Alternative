#![forbid(unsafe_code)]
pub const RENDERER_ABI: u16 = 1;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_REQUEST_BYTES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command { Ping, Version }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error { Oversize, Invalid, Denied, Incompatible, NotReady, InvalidPath, UnknownMethod }

pub fn decode(wire: &str) -> Result<Command, Error> {
    if wire.len() > MAX_REQUEST_BYTES { return Err(Error::Oversize); }
    match wire {
        "v1:ping" => Ok(Command::Ping),
        "v1:app.version" => Ok(Command::Version),
        _ => Err(Error::Invalid),
    }
}
#[derive(Default)]
pub struct Capabilities { ping: bool, version: bool }
impl Capabilities {
    pub fn read_only() -> Self { Self { ping: true, version: true } }
    pub fn dispatch(&self, wire: &str) -> Result<&'static str, Error> {
        match decode(wire)? {
            Command::Ping if self.ping => Ok("pong"),
            Command::Version if self.version => Ok(VERSION),
            _ => Err(Error::Denied),
        }
    }
}
pub trait Renderer {
    fn abi(&self) -> u16;
    fn start(&mut self) -> Result<(), Error>;
    fn stop(&mut self);
}
#[derive(Default)]
pub struct Headless { running: bool }
impl Headless { pub fn running(&self) -> bool { self.running } }
impl Renderer for Headless {
    fn abi(&self) -> u16 { RENDERER_ABI }
    fn start(&mut self) -> Result<(), Error> {
        if self.running { return Err(Error::NotReady); }
        self.running = true; Ok(())
    }
    fn stop(&mut self) { self.running = false; }
}
pub fn start_renderer(renderer: &mut dyn Renderer) -> Result<(), Error> {
    if renderer.abi() != RENDERER_ABI { return Err(Error::Incompatible); }
    renderer.start()
}

pub mod native_gate;

// OMEGA foundation: independent lexical path and unversioned compatibility APIs.
use std::path::{Component, Path, PathBuf};


/// Lexical confinement only. A future host must additionally canonicalize and
/// prevent symlink races before opening assets.
pub fn asset_path(root: &Path, relative: &str) -> Result<PathBuf, Error> {
    if relative.is_empty() || relative.chars().any(|c| matches!(c, '\\' | ':' | '\0' | '%')) {
        return Err(Error::InvalidPath);
    }
    let p = Path::new(relative);
    if p.components().any(|c| !matches!(c, Component::Normal(_))) ||
        relative.split('/').any(|s| s.is_empty() || s == "." || s == "..") {
        return Err(Error::InvalidPath);
    }
    Ok(root.join(p))
}

pub fn dispatch(method: &str, granted: &[&str]) -> Result<&'static str, Error> {
    if method != "app.version" { return Err(Error::UnknownMethod); }
    if !granted.contains(&"app.version") { return Err(Error::Denied); }
    Ok(env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_asset() {
        assert_eq!(asset_path(Path::new("assets"), "ui/index.html").unwrap(), Path::new("assets").join("ui/index.html"));
    }
    #[test] fn traversal() {
        for p in ["../secret", "/etc/passwd", "C:/secret", "a/../b", "a\\b", "%2e%2e/x"] {
            assert_eq!(asset_path(Path::new("assets"), p), Err(Error::InvalidPath));
        }
    }
    #[test] fn capability_required() {
        assert_eq!(dispatch("app.version", &[]), Err(Error::Denied));
        assert_eq!(dispatch("app.version", &["app.version"]), Ok("0.1.0"));
        assert_eq!(dispatch("shell.exec", &["shell.exec"]), Err(Error::UnknownMethod));
    }
}

pub mod wire;
pub mod window;

pub mod abi;
pub mod lifecycle;
