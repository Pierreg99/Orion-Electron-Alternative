# Orion Masterclass – EN (foundations)
1. Run cargo test --locked --offline; the core has no third-party dependencies.
2. cargo run --locked --offline -- demo exercises headless lifecycle and an allowed ping.
3. cargo run --locked --offline -- invoke v1:app.version exercises an exact versioned command. Unknown and oversized requests are rejected.
4. node sdk/bridge.test.mjs exercises the injected JS bridge; it is not native IPC or a complete Electron API.
5. Run cargo run --manifest-path desktop/Cargo.toml after checking platform prerequisites. GUI and security verification remain open.
6. Add negative tests before enabling any new host capability; renderer input cannot grant permissions.
7. Use ROADMAP.md for phases and EVIDENCE.md for actual test results. Never treat a queued job as a pass.
