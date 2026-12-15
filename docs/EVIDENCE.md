# Wave 01 evidence
Date: 2026-12-15. Baseline main: 6eeffa6095ce0b71350f3c3dce426d767802debc, README only, no open PR or CI runs at inventory.
Code commit: c0783789dc8b749ff0d14a3395eea422a1865694.
## Verified
- GitHub Actions run [49443901280](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49443901280), job [152199964383](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49443901280/job/152199964383), conclusion success. Actual job logs fetched.
- rustc 1.100.1, cargo 1.100.1. cargo test --locked --offline: 12 passed, 0 failed (integration tests: counts_utf8_bytes, default_denies, lifecycle, rejects_abi, rejects_extra, rejects_large, rejects_unknown, rejects_version, ping, version, cli_demo, cli_rejects_shell).
- cargo build --locked --offline: success; cargo run --locked --offline -- demo: pong; node sdk/bridge.test.mjs: bridge assertions: 8.
- Eight assertions also passed in a JS isolate. Local Node v22.16.0 execution of both reconstructed SDK files returned bridge assertions: 8; git hash-object matched remote blobs exactly: bridge.mjs 4a14549d5a8898493663fef76088c1d014904367, bridge.test.mjs 91626b8850cf631ea2ae70009ec799ca3c50f242.
- Local rustc/Cargo unavailable; Rust verification is remote CI, not a local execution.
## Open gates
- Native Wry/Tao prototype: NOT_RUN; direct versions fixed, transitive lockfile missing. Native workflow is manual only and may require presence on default branch for dispatch; do not merge to bypass this. Desktop isn't wired to Renderer trait or IPC. Native GUI, origin/popup/resource isolation, OS sandbox, signed packages, mobile, WASM execution, performance and independent audit are unverified or open.
- No other repositories changed, no private content imported, no paid runner requested, no merge or release.
- 12 narrowly scoped foundation gates accepted; 2 native source phases unverified; 86 open. No claim of full framework completion.
