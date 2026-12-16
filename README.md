<p align="center"><img src="assets/orion.svg" alt="Orion ULTRA" width="900"></p>

# Orion ULTRA
**A modular Electron alternative in development | Modulare Electron-Alternative in Entwicklung**

[![Core CI](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/workflows/core.yml/badge.svg)](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/workflows/core.yml)

[Quickstart](#quickstart) · [Roadmap](docs/ROADMAP.md) · [Master Handoff](docs/HANDOFF.md) · [Delivery Plan](docs/ROADMAP-PLAN.md) · [Architecture](docs/ARCHITECTURE.md) · [Evidence](docs/EVIDENCE.md) · [Masterclass DE](docs/MASTERCLASS-DE.md) · [Masterclass EN](docs/MASTERCLASS-EN.md)

<img src="assets/runtime.svg" width="42" alt="Runtime"/> **Unified foundation** — Astra renderer, bounded native IPC and CLI plus OMEGA lexical asset validation, binary wire codec and platform-neutral window contract.

## Quickstart
```sh
cargo test --locked --offline
cargo run --locked --offline -- demo
cargo run --locked --offline -- doctor
node sdk/bridge.test.mjs
```
Native prototype (separate dependencies; Linux X11 requires GTK3/WebKitGTK 4.1; Windows requires WebView2; macOS uses WKWebView):
```sh
cargo run --locked --manifest-path desktop/Cargo.toml
```
Verified Wave 05 (0974254e): Windows, macOS, Linux X11 and headless Wayland native smoke passed. Wave 06 (c055efe8): 49 Rust tests and 8 JS assertions per platform, Windows and Linux native smoke passed, including interactive X11 popup/close; macOS replay queued at refresh. See [current evidence and blockers](docs/HANDOFF.md). Native IPC is read-only; no Node integration, shell execution or filesystem access. Not a drop-in replacement. No CEF, WASM execution, mobile, installer or signed update implementation yet. No measured performance claims.

[Report an issue](https://github.com/Pierreg99/Orion-Electron-Alternative/issues) · [Review changes](https://github.com/Pierreg99/Orion-Electron-Alternative/pulls)

License decision pending; no license grant is implied.

## OMEGA compatibility / Kompatibilität
`cargo run --locked --offline --bin orion-core` runs the original OMEGA CLI; `cargo run --locked --offline` retains the OMEGA no-argument output. The OMGA codec remains separate from native IPC; lexical asset validation does not establish filesystem confinement.

[OMEGA contract](contracts/omega-foundation.v0.json) · [OMEGA roadmap](docs/ROADMAP-50.md) · [OMEGA verification](docs/VERIFICATION.md) · [Wire format](docs/WIRE-V1.md) · [Reconciliation evidence](docs/MERGE-RECONCILIATION.md)

Federation: [OmegaMPP](https://github.com/Pierreg99/OmegaMPP) · [PHP-OM](https://github.com/Pierreg99/PHP-OM) · [Runtimes-OM](https://github.com/Pierreg99/Runtimes-OM).
