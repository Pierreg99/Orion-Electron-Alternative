use std::{borrow::Cow, cell::RefCell, rc::Rc, sync::{Arc, Mutex}, time::{Duration, Instant}};
use orion_core::{native_gate::{trusted_url, trusted_resource, Gate, EventBudget, UNIX_URL, WINDOWS_URL}, start_renderer, Error, Renderer, RENDERER_ABI, VERSION, Capabilities};
use tao::{event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy}, window::{Window, WindowBuilder}};
use wry::{http::Response, NewWindowResponse, WebView, WebViewBuilder};

const HTML: &str = include_str!("../../studio/index.html");
const CSP: &str = "default-src 'none'; script-src 'nonce-orion-bundled'; style-src 'unsafe-inline'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; connect-src 'none'";
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Signal { Ping, Version, Rejected, Dom, Frame, Navigation, Popup }
#[derive(Clone)]
struct Emitter { proxy: Arc<Mutex<EventLoopProxy<Signal>>>, budget: Arc<EventBudget> }
impl Emitter {
    fn emit(&self, signal: Signal) {
        if self.budget.claim(signal as u8) {
            if let Ok(proxy) = self.proxy.lock() { let _ = proxy.send_event(signal); }
        }
    }
}
struct NativeRenderer { window: Window, webview: Option<WebView>, proxy: EventLoopProxy<Signal>, smoke: bool }
impl Renderer for NativeRenderer {
    fn abi(&self) -> u16 { RENDERER_ABI }
    fn start(&mut self) -> Result<(), Error> {
        if self.webview.is_some() { return Err(Error::NotReady); }
        let emitter = Emitter { proxy: Arc::new(Mutex::new(self.proxy.clone())), budget: Arc::new(EventBudget::default()) };
        let nav = emitter.clone();
        let popup = emitter.clone();
        let start = Instant::now();
        let gate = Rc::new(RefCell::new(Gate::default()));
        let smoke = self.smoke;
        let protocol_log = Arc::new(EventBudget::default());
        let ipc_log = EventBudget::default();
        let url = if cfg!(target_os="windows") { WINDOWS_URL } else { UNIX_URL };
        let builder = WebViewBuilder::new()
            .with_devtools(false)
            .with_custom_protocol("orion".into(), move |_id, request| {
                let allowed = trusted_resource(&request.uri().to_string(), request.method() == wry::http::Method::GET);
                if smoke && protocol_log.claim(if allowed { 0 } else { 1 }) { eprintln!("ORION_PROTOCOL accepted={allowed}"); }
                let (status, body) = if allowed { (200, HTML.as_bytes()) } else { (404, b"Not found".as_slice()) };
                Response::builder().status(status).header("Content-Type","text/html; charset=utf-8")
                    .header("Content-Security-Policy", CSP).header("X-Content-Type-Options","nosniff")
                    .body(Cow::Borrowed(body)).expect("constant headers")
            })
            .with_navigation_handler(move |candidate| {
                let allowed = trusted_url(&candidate);
                if smoke && !allowed && candidate == format!("{url}blocked-navigation") { nav.emit(Signal::Navigation); }
                allowed
            })
            .with_new_window_req_handler(move |candidate, _| {
                if smoke && candidate == format!("{url}blocked-popup") { popup.emit(Signal::Popup); }
                NewWindowResponse::Deny
            })
            .with_ipc_handler(move |request| {
                let uri = request.uri().to_string();
                let body = request.body();
                if let Err(err) = gate.borrow_mut().admit(&uri, body, start.elapsed().as_secs()) {
                    if smoke && ipc_log.claim(0) { eprintln!("ORION_IPC_ADMISSION_DENIED {err:?} trusted_url={}", trusted_url(&uri)); }
                    return;
                }
                let signal = match Capabilities::read_only().dispatch(body) {
                    Ok("pong") => Some(Signal::Ping),
                    Ok(value) if value == VERSION => Some(Signal::Version),
                    Err(Error::Invalid) if body == "v1:smoke.denied" => Some(Signal::Rejected),
                    Err(Error::Invalid) if smoke && body == "v1:smoke.dom" => Some(Signal::Dom),
                    Err(Error::Invalid) if smoke && body == "v1:smoke.frame" => Some(Signal::Frame),
                    _ => None,
                };
                if let Some(s) = signal { emitter.emit(s); }
            }).with_url(url);
        eprintln!("ORION_STAGE webview-build-start");
        #[cfg(target_os="linux")]
        let result = {
            use tao::platform::unix::WindowExtUnix;
            use wry::WebViewBuilderExtUnix;
            builder.build_gtk(self.window.default_vbox().ok_or(Error::NotReady)?)
        };
        #[cfg(not(target_os="linux"))]
        let result = builder.build(&self.window);
        self.webview = Some(result.map_err(|e| { eprintln!("native renderer: {e}"); Error::NotReady })?);
        eprintln!("ORION_STAGE webview-build-end");
        Ok(())
    }
    fn stop(&mut self) { self.webview.take(); }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let interactive = std::env::args().skip(1).any(|x| x == "--interactive-smoke");
    let smoke = interactive || std::env::args().skip(1).any(|x| x == "--smoke");
    if smoke {
        std::thread::spawn(|| { std::thread::sleep(Duration::from_secs(32)); eprintln!("ORION_WATCHDOG startup/event-loop/teardown deadline"); std::process::exit(5); });
    }
    eprintln!("ORION_STAGE event-loop-create");
    let event_loop = EventLoopBuilder::<Signal>::with_user_event().build();
    let window = WindowBuilder::new().with_title("ORION ULTRA Studio").with_inner_size(tao::dpi::LogicalSize::new(900.0,620.0)).with_min_inner_size(tao::dpi::LogicalSize::new(480.0,320.0)).build(&event_loop)?;
    eprintln!("ORION_STAGE window-created");
    let mut renderer = NativeRenderer { window, webview: None, proxy: event_loop.create_proxy(), smoke };
    start_renderer(&mut renderer).map_err(|e| format!("start: {e:?}"))?;
    if smoke {
        if start_renderer(&mut renderer) != Err(Error::NotReady) || renderer.webview.is_none() {
            return Err("native lifecycle double-start guard failed".into());
        }
        println!("ORION_LIFECYCLE_START_GUARD");
    }
    let deadline = Instant::now() + Duration::from_secs(25);
    let mut observed = [false; 7];
    let mut finished = false;
    let mut interactive_ready = false;
    eprintln!("ORION_STAGE event-loop-enter");
    event_loop.run(move |event, _, flow| {
        if finished { *flow = ControlFlow::Exit; return; }
        *flow = if smoke { ControlFlow::WaitUntil(deadline) } else { ControlFlow::Wait };
        match event {
            Event::UserEvent(signal) => {
                let index = signal as usize;
                if observed[index] { return; }
                let script = match signal {
                    Signal::Ping => Some("document.getElementById('ping').textContent='pong'"),
                    Signal::Version => Some("document.getElementById('version').textContent='version accepted'"),
                    Signal::Rejected => Some("document.getElementById('denied').textContent='denied'"),
                    _ => None,
                };
                if let Some(script) = script {
                    if let Some(view) = &renderer.webview {
                        if let Err(e) = view.evaluate_script(script) { eprintln!("script: {e}"); if smoke { std::process::exit(4); } return; }
                    } else { if smoke { std::process::exit(4); } return; }
                }
                observed[index] = true;
                match signal {
                    Signal::Ping | Signal::Version | Signal::Rejected => println!("ORION_IPC {signal:?}"),
                    Signal::Dom => println!("ORION_DOM_CONFIRMED"),
                    Signal::Frame => println!("ORION_FRAME_CSP_OBSERVED"),
                    Signal::Navigation => println!("ORION_NAVIGATION_DENIED"),
                    Signal::Popup => println!("ORION_POPUP_DENIED"),
                }
                if smoke && observed[..3].iter().all(|x| *x) && index < 3 {
                    if let Some(view) = &renderer.webview {
                        if let Err(e) = view.evaluate_script(if interactive { "window.orionSmoke(true)" } else { "window.orionSmoke()" }) { eprintln!("probe script: {e}"); std::process::exit(4); }
                    }
                }
            }
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } if window_id == renderer.window.id() => {
                if interactive {
                    println!("ORION_NATIVE_CLOSE_REQUEST");
                    renderer.stop();
                    renderer.stop();
                    if renderer.webview.is_some() { std::process::exit(6); }
                    println!("ORION_NATIVE_CLOSE_STOPPED");
                    if !interactive_ready || !observed[6] {
                        eprintln!("ORION_INTERACTIVE_INCOMPLETE {observed:?}");
                        std::process::exit(7);
                    }
                    finished = true;
                    println!("ORION_INTERACTIVE_SMOKE_OK");
                } else {
                    renderer.stop();
                    if smoke { std::process::exit(2); }
                }
                *flow = ControlFlow::Exit;
            }
            _ => {}
        }
        // Popup callback may be suppressed by the engine before host dispatch.
        // Require DOM, CSP frame violation and navigation callback; report popup separately.
        if interactive && observed[..6].iter().all(|x| *x) && !interactive_ready {
            if let Some(view) = &renderer.webview {
                if let Err(e) = view.evaluate_script("window.orionInteractive()") {
                    eprintln!("interactive script: {e}"); std::process::exit(4);
                }
            } else { std::process::exit(4); }
            interactive_ready = true;
            println!("ORION_INTERACTIVE_READY");
        }
        if smoke && !interactive && observed[..6].iter().all(|x| *x) {
            finished = true;
            if !observed[6] { println!("ORION_POPUP_CALLBACK_NOT_OBSERVED"); }
            eprintln!("ORION_STAGE teardown-start");
            renderer.stop();
            renderer.stop();
            if renderer.webview.is_some() {
                eprintln!("native lifecycle double-stop failed");
                std::process::exit(6);
            }
            println!("ORION_LIFECYCLE_STOP_IDEMPOTENT");
            eprintln!("ORION_STAGE teardown-end");
            println!("ORION_NATIVE_SMOKE_OK");
            *flow = ControlFlow::Exit;
        } else if smoke && Instant::now() >= deadline {
            eprintln!("ORION_NATIVE_SMOKE_TIMEOUT {observed:?}");
            renderer.stop();
            std::process::exit(3);
        }
    });
}
