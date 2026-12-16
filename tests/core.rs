use orion_core::*;
#[test] fn ping() { assert_eq!(Capabilities::read_only().dispatch("v1:ping"), Ok("pong")); }
#[test] fn version() { assert_eq!(Capabilities::read_only().dispatch("v1:app.version"), Ok(VERSION)); }
#[test] fn default_denies() { assert_eq!(Capabilities::default().dispatch("v1:ping"), Err(Error::Denied)); }
#[test] fn rejects_unknown() { assert_eq!(decode("v1:shell.exec"), Err(Error::Invalid)); }
#[test] fn rejects_version() { assert_eq!(decode("v2:ping"), Err(Error::Invalid)); }
#[test] fn rejects_extra() { assert_eq!(decode("v1:ping\n"), Err(Error::Invalid)); }
#[test] fn rejects_large() { assert_eq!(decode(&"x".repeat(65)), Err(Error::Oversize)); }
#[test] fn counts_utf8_bytes() { assert_eq!(decode(&"é".repeat(33)), Err(Error::Oversize)); }
#[test] fn lifecycle() {
    let mut r = Headless::default();
    assert!(!r.running()); assert_eq!(start_renderer(&mut r), Ok(()));
    assert!(r.running()); assert_eq!(r.start(), Err(Error::NotReady));
    r.stop(); assert!(!r.running()); assert_eq!(r.start(), Ok(()));
}
#[test] fn rejects_abi() {
    struct Old;
    impl Renderer for Old {
        fn abi(&self) -> u16 { 0 }
        fn start(&mut self) -> Result<(), Error> { panic!("must not start") }
        fn stop(&mut self) {}
    }
    assert_eq!(start_renderer(&mut Old), Err(Error::Incompatible));
}
#[test] fn cli_demo() {
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_orion")).arg("demo").output().unwrap();
    assert!(r.status.success()); assert_eq!(r.stdout, b"pong\n");
}
#[test] fn cli_rejects_shell() {
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_orion")).args(["invoke","v1:shell.exec"]).output().unwrap();
    assert!(!r.status.success());
}
