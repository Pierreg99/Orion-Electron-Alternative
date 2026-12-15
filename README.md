<p align="center"><img src="assets/orion.svg" alt="Orion ULTRA" width="900"></p>

# Orion ULTRA
**A modular Electron alternative in development | Modulare Electron-Alternative in Entwicklung**

[![Core CI](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/workflows/core.yml/badge.svg)](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/workflows/core.yml)

[Quickstart](#quickstart) · [Roadmap](docs/ROADMAP.md) · [Architecture](docs/ARCHITECTURE.md) · [Evidence](docs/EVIDENCE.md) · [Masterclass DE](docs/MASTERCLASS-DE.md) · [Masterclass EN](docs/MASTERCLASS-EN.md)

<img src="assets/runtime.svg" width="42" alt="Runtime"/> **Wave 01** — dependency-free Rust CLI, versioned renderer trait, deny-by-default command dispatcher, injected JS bridge and read-only native desktop prototype.

## Quickstart
```sh
cargo test --locked --offline
cargo run --locked --offline -- demo
cargo run --locked --offline -- doctor
node sdk/bridge.test.mjs
```
Native prototype (separate dependencies; Linux X11 requires GTK3/WebKitGTK 4.1; Windows requires WebView2; macOS uses WKWebView):
```sh
cargo run --manifest-path desktop/Cargo.toml
```
Native build and display are **unverified**. No Node integration, no shell execution, no filesystem access, no native IPC exposed. Not a drop-in replacement. No CEF, WASM execution, mobile, installer or signed update implementation yet. No measured performance claims.

[Report an issue](https://github.com/Pierreg99/Orion-Electron-Alternative/issues) · [Review changes](https://github.com/Pierreg99/Orion-Electron-Alternative/pulls)

License decision pending; no license grant is implied.
