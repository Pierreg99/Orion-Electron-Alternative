use orion_core::{asset_path, dispatch, wire, window::WindowSpec, Capabilities, Error, VERSION};
use std::path::Path;
#[test] fn both_dispatch_contracts_remain_distinct() {
    assert_eq!(dispatch("app.version", &["app.version"]), Ok(VERSION));
    assert_eq!(dispatch("v1:app.version", &["v1:app.version"]), Err(Error::UnknownMethod));
    assert_eq!(Capabilities::read_only().dispatch("app.version"), Err(Error::Invalid));
    assert_eq!(Capabilities::read_only().dispatch("v1:app.version"), Ok(VERSION));
}
#[test] fn omega_frame_is_not_a_native_capability() {
    let frame = wire::encode(2, b"app.version").unwrap();
    assert_eq!(wire::decode(&frame).unwrap().payload, b"app.version");
    assert_eq!(Capabilities::default().dispatch("v1:app.version"), Err(Error::Denied));
}
#[test] fn omega_asset_and_window_validation_preserved() {
    assert!(asset_path(Path::new("assets"), "ui/index.html").is_ok());
    assert_eq!(asset_path(Path::new("assets"), "../secret"), Err(Error::InvalidPath));
    assert!(WindowSpec {title: "Orion".into(),width: 900,height: 620}.validate().is_ok());
}
#[test] fn both_cli_names_preserve_omega_default() {
    for exe in [env!("CARGO_BIN_EXE_orion"),env!("CARGO_BIN_EXE_orion-core")] {
        let out=std::process::Command::new(exe).output().unwrap();
        assert!(out.status.success());
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(),format!("Orion core {VERSION}"));
    }
}
