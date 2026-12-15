#![forbid(unsafe_code)]
pub const RENDERER_ABI: u16 = 1;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_REQUEST_BYTES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command { Ping, Version }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error { Oversize, Invalid, Denied, Incompatible, NotReady }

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
