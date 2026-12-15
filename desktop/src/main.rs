use tao::{event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use wry::WebViewBuilder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().with_title("ORION ULTRA Studio").build(&event_loop)?;
    // Read-only bundled page; no native IPC, remote navigation or privileged commands.
    let webview = WebViewBuilder::new()
        .with_html(include_str!("../../studio/index.html"))
        .with_navigation_handler(|url| url == "about:blank" || url.starts_with("data:text/html,"))
        .build(&window)?;
    event_loop.run(move |event, _, control_flow| {
        let _keep_alive = (&window, &webview);
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
        }
    });
}
