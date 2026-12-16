use orion_core::{start_renderer, Capabilities, Headless, Renderer, VERSION};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => println!("Orion core {}", orion_core::dispatch("app.version", &["app.version"]).expect("fixed method")),
        [cmd] if cmd == "--version" => println!("orion {VERSION}"),
        [cmd] if cmd == "doctor" => {
            println!("core={VERSION} renderer_abi=1 native=not-probed");
        }
        [cmd] if cmd == "demo" => {
            let mut renderer = Headless::default();
            if let Err(e) = start_renderer(&mut renderer) {
                eprintln!("{e:?}"); return ExitCode::FAILURE;
            }
            println!("{}", Capabilities::read_only().dispatch("v1:ping").expect("fixed request"));
            renderer.stop();
        }
        [cmd, request] if cmd == "invoke" => match Capabilities::read_only().dispatch(request) {
            Ok(value) => println!("{value}"),
            Err(e) => { eprintln!("{e:?}"); return ExitCode::FAILURE; }
        },
        _ => {
            eprintln!("Usage: orion --version | doctor | demo | invoke <v1:ping|v1:app.version>");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
