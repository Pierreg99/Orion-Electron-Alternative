use std::{borrow::Cow, cell::RefCell, rc::Rc, time::{Duration, Instant}};
use orion_core::{native_gate::{trusted_url, Gate, UNIX_URL, WINDOWS_URL}, start_renderer, Error, Renderer, RENDERER_ABI, VERSION};
use tao::{event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy}, window::{Window, WindowBuilder}};
use wry::{http::Response, NewWindowResponse, WebView, WebViewBuilder};

const HTML: &str = include_str!("../../studio/index.html");
const CSP: &str = "default-src 'none'; script-src 'nonce-orion-bundled'; style-src 'unsafe-inline'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; connect-src 'none'";
#[derive(Debug, Clone, Copy)]
enum Signal { Ping, Version, Rejected }
struct NativeRenderer { window: Window, webview: Option<WebView>, proxy: EventLoopProxy<Signal> }
impl Renderer for NativeRenderer {
    fn abi(&self) -> u16 { RENDERER_ABI }
    fn start(&mut self) -> Result<(), Error> {
        if self.webview.is_some() { return Err(Error::NotReady); }
        let proxy = self.proxy.clone();
        let start = Instant::now();
        let gate = Rc::new(RefCell::new(Gate::default()));
        let url = if cfg!(target_os="windows") { WINDOWS_URL } else { UNIX_URL };
        let builder = WebViewBuilder::new()
            .with_devtools(false)
            .with_custom_protocol("orion".into(), move |_id, request| {
                let allowed = request.method() == wry::http::Method::GET && trusted_url(&request.uri().to_string());
                let (status, body) = if allowed { (200, HTML.as_bytes()) } else { (404, b"Not found".as_slice()) };
                Response::builder().status(status).header("Content-Type","text/html; charset=utf-8")
                    .header("Content-Security-Policy", CSP).header("X-Content-Type-Options","nosniff")
                    .body(Cow::Borrowed(body)).expect("constant headers")
            })
            .with_navigation_handler(|url| trusted_url(&url))
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_ipc_handler(move |request| {
                let result = gate.borrow_mut().invoke(&request.uri().to_string(), request.body(), start.elapsed().as_secs());
                let signal = match result {
                    Ok("pong") => Some(Signal::Ping),
                    Ok(value) if value == VERSION => Some(Signal::Version),
                    Err(Error::Invalid) if trusted_url(&request.uri().to_string()) && request.body() == "v1:smoke.denied" => Some(Signal::Rejected),
                    _ => None,
                };
                if let Some(s) = signal { let _ = proxy.send_event(s); }
            }).with_url(url);
        #[cfg(target_os="linux")]
        let result = {
            use tao::platform::unix::WindowExtUnix;
            use wry::WebViewBuilderExtUnix;
            builder.build_gtk(self.window.default_vbox().ok_or(Error::NotReady)?)
        };
        #[cfg(not(target_os="linux"))]
        let result = builder.build(&self.window);
        self.webview = Some(result.map_err(|e| { eprintln!("native renderer: {e}"); Error::NotReady })?);
        Ok(())
    }
    fn stop(&mut self) { self.webview.take(); }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().skip(1).any(|x| x == "--smoke");
    let event_loop = EventLoopBuilder::<Signal>::with_user_event().build();
    let window = WindowBuilder::new().with_title("ORION ULTRA Studio").with_inner_size(tao::dpi::LogicalSize::new(900.0,620.0)).with_min_inner_size(tao::dpi::LogicalSize::new(480.0,320.0)).build(&event_loop)?;
    let mut renderer = NativeRenderer { window, webview: None, proxy: event_loop.create_proxy() };
    start_renderer(&mut renderer).map_err(|e| format!("start: {e:?}"))?;
    let deadline = Instant::now() + Duration::from_secs(25);
    let mut observed = (false,false,false);
    let mut finished = false;
    event_loop.run(move |event, _, flow| {
        if finished { *flow = ControlFlow::Exit; return; }
        *flow = if smoke { ControlFlow::WaitUntil(deadline) } else { ControlFlow::Wait };
        match event {
            Event::UserEvent(signal) => {
                let (flag, script) = match signal {
                    Signal::Ping => (&mut observed.0, "document.getElementById('ping').textContent='pong'"),
                    Signal::Version => (&mut observed.1, "document.getElementById('version').textContent='version accepted'"),
                    Signal::Rejected => (&mut observed.2, "document.getElementById('denied').textContent='denied'"),
                };
                if !*flag {
                    if let Some(view) = &renderer.webview {
                        if let Err(e) = view.evaluate_script(script) {
                            eprintln!("script: {e}");
                            if smoke { std::process::exit(4); }
                            return;
                        }
                    } else { if smoke { std::process::exit(4); } return; }
                    *flag = true;
                    println!("ORION_IPC {signal:?}");
                }
            }
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } if window_id == renderer.window.id() => {
                renderer.stop();
                if smoke { std::process::exit(2); }
                *flow = ControlFlow::Exit;
            }
            _ => {}
        }
        if smoke && observed == (true,true,true) {
            finished = true;
            println!("ORION_NATIVE_SMOKE_OK");
            renderer.stop();
            *flow = ControlFlow::Exit;
        } else if smoke && Instant::now() >= deadline {
            eprintln!("ORION_NATIVE_SMOKE_TIMEOUT {observed:?}");
            renderer.stop();
            std::process::exit(3);
        }
    });
}
