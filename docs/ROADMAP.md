# Orion ULTRA – 100-phase register

States: `ACCEPTED_WAVE01` means the narrow named foundation gate was demonstrated in the baseline inventory, source inspection or core CI run 49443901280; not product/release acceptance. `IMPLEMENTED_UNVERIFIED` means source exists but native gate is unverified. `OPEN` is unimplemented. Wave 04 baseline: 23 accepted (including Windows build only, not Windows runtime); 3 implemented/unverified (017, 025, 026); 74 open. Wave 06 baseline: 24 historical narrow gates accepted (including 025 host event budget and rate only); 2 partial (017, 026); 74 open. Wave 05 commit 0974254e passed 45 Rust and 8 JS per platform, all four native smoke environments, lock replay. Unified OMEGA descendant 7b634f42 passed 49 Rust and 8 JS per platform. X11 interactive popup and close probes added; Wave 06 core run 49818731684 passed 49 Rust/8 JS on all three platforms; native run 49818731635 Windows and Linux passed (including X11 interactive close/popup and Wayland standard smoke); macOS replay queued at refresh. See [handoff](HANDOFF.md) and [dependency-first plan](ROADMAP-PLAN.md). Internal transport queues, hostile frame isolation and actual release remain open.

## Foundation

- 001 | ACCEPTED_WAVE01 | Pin baseline | Gate: demonstrate the named result with reproducible evidence.
- 002 | ACCEPTED_WAVE01 | Document architecture decision | Gate: demonstrate the named result with reproducible evidence.
- 003 | ACCEPTED_WAVE01 | Create dependency-free Rust core | Gate: demonstrate the named result with reproducible evidence.
- 004 | ACCEPTED_WAVE01 | Define renderer ABI v1 | Gate: demonstrate the named result with reproducible evidence.
- 005 | ACCEPTED_WAVE01 | Implement headless renderer | Gate: demonstrate the named result with reproducible evidence.
- 006 | ACCEPTED_WAVE01 | Bound IPC wire format | Gate: demonstrate the named result with reproducible evidence.
- 007 | ACCEPTED_WAVE01 | Enforce explicit command capabilities | Gate: demonstrate the named result with reproducible evidence.
- 008 | ACCEPTED_WAVE01 | Implement runtime CLI | Gate: demonstrate the named result with reproducible evidence.
- 009 | ACCEPTED_WAVE01 | Add core regression tests | Gate: demonstrate the named result with reproducible evidence.
- 010 | ACCEPTED_WAVE01 | Verify core CI | Gate: demonstrate the named result with reproducible evidence.
## Desktop

- 011 | ACCEPTED_WAVE02 | Create Wry/Tao adapter | Gate: demonstrate the named result with reproducible evidence.
- 012 | ACCEPTED_WAVE02 | Render bundled dashboard | Gate: demonstrate the named result with reproducible evidence.
- 013 | ACCEPTED_WAVE02 | Verify Linux X11 build | Gate: demonstrate the named result with reproducible evidence.
- 014 | ACCEPTED_WAVE03 | Verify Windows WebView2 build | Gate: demonstrate the named result with reproducible evidence.
- 015 | ACCEPTED_WAVE03 | Verify macOS WKWebView build | Gate: demonstrate the named result with reproducible evidence.
- 016 | ACCEPTED_WAVE03 | Exercise Wayland adapter | Gate: demonstrate the named result with reproducible evidence.
- 017 | IMPLEMENTED_UNVERIFIED | Implement window lifecycle events | Gate: demonstrate the named result with reproducible evidence.
- 018 | OPEN | Add multi-window routing | Gate: demonstrate the named result with reproducible evidence.
- 019 | OPEN | Add native menus and tray | Gate: demonstrate the named result with reproducible evidence.
- 020 | ACCEPTED_WAVE02 | Verify native UI smoke tests | Gate: demonstrate the named result with reproducible evidence.
## Security

- 021 | ACCEPTED_WAVE02 | Define trusted origin policy | Gate: demonstrate the named result with reproducible evidence.
- 022 | ACCEPTED_WAVE02 | Connect native IPC transport | Gate: demonstrate the named result with reproducible evidence.
- 023 | ACCEPTED_WAVE02 | Bind permissions to native window | Gate: demonstrate the named result with reproducible evidence.
- 024 | OPEN | Validate structured payload schema | Gate: demonstrate the named result with reproducible evidence.
- 025 | ACCEPTED_WAVE05 | Bound queues and rate | Gate: demonstrate the named result with reproducible evidence.
- 026 | IMPLEMENTED_UNVERIFIED | Add navigation and popup tests | Gate: demonstrate the named result with reproducible evidence.
- 027 | OPEN | Add file capability handles | Gate: demonstrate the named result with reproducible evidence.
- 028 | OPEN | Add OS sandbox | Gate: demonstrate the named result with reproducible evidence.
- 029 | OPEN | Threat-model update path | Gate: demonstrate the named result with reproducible evidence.
- 030 | OPEN | Independent security review | Gate: demonstrate the named result with reproducible evidence.
## Compatibility

- 031 | OPEN | Define Electron migration matrix | Gate: demonstrate the named result with reproducible evidence.
- 032 | ACCEPTED_WAVE01 | Implement injected invoke bridge | Gate: demonstrate the named result with reproducible evidence.
- 033 | ACCEPTED_WAVE01 | Verify JS bridge regressions | Gate: demonstrate the named result with reproducible evidence.
- 034 | OPEN | Implement event subscriptions | Gate: demonstrate the named result with reproducible evidence.
- 035 | OPEN | Implement app lifecycle facade | Gate: demonstrate the named result with reproducible evidence.
- 036 | OPEN | Implement BrowserWindow subset | Gate: demonstrate the named result with reproducible evidence.
- 037 | OPEN | Implement dialog adapter | Gate: demonstrate the named result with reproducible evidence.
- 038 | OPEN | Implement clipboard adapter | Gate: demonstrate the named result with reproducible evidence.
- 039 | OPEN | Build migration tool | Gate: demonstrate the named result with reproducible evidence.
- 040 | OPEN | Run reference Electron app migration | Gate: demonstrate the named result with reproducible evidence.
## Developer experience

- 041 | OPEN | Create project templates | Gate: demonstrate the named result with reproducible evidence.
- 042 | OPEN | Implement CLI build command | Gate: demonstrate the named result with reproducible evidence.
- 043 | OPEN | Implement CLI dev command | Gate: demonstrate the named result with reproducible evidence.
- 044 | OPEN | Implement CLI package command | Gate: demonstrate the named result with reproducible evidence.
- 045 | OPEN | Build Studio project editor | Gate: demonstrate the named result with reproducible evidence.
- 046 | OPEN | Implement Studio logs | Gate: demonstrate the named result with reproducible evidence.
- 047 | OPEN | Integrate inspector | Gate: demonstrate the named result with reproducible evidence.
- 048 | OPEN | Add profiler export | Gate: demonstrate the named result with reproducible evidence.
- 049 | OPEN | Accessibility review | Gate: demonstrate the named result with reproducible evidence.
- 050 | OPEN | End-to-end developer workflow | Gate: demonstrate the named result with reproducible evidence.
## Plugins

- 051 | OPEN | Define WASM manifest | Gate: demonstrate the named result with reproducible evidence.
- 052 | OPEN | Validate manifest version | Gate: demonstrate the named result with reproducible evidence.
- 053 | OPEN | Integrate bounded interpreter | Gate: demonstrate the named result with reproducible evidence.
- 054 | OPEN | Enforce memory limit | Gate: demonstrate the named result with reproducible evidence.
- 055 | OPEN | Enforce fuel limit | Gate: demonstrate the named result with reproducible evidence.
- 056 | OPEN | Deny ambient filesystem | Gate: demonstrate the named result with reproducible evidence.
- 057 | OPEN | Deny ambient network | Gate: demonstrate the named result with reproducible evidence.
- 058 | OPEN | Version host SDK | Gate: demonstrate the named result with reproducible evidence.
- 059 | OPEN | Implement plugin registry | Gate: demonstrate the named result with reproducible evidence.
- 060 | OPEN | Adversarial plugin regression | Gate: demonstrate the named result with reproducible evidence.
## Rendering

- 061 | OPEN | Prototype CEF adapter | Gate: demonstrate the named result with reproducible evidence.
- 062 | OPEN | Check CEF licensing and distribution | Gate: demonstrate the named result with reproducible evidence.
- 063 | OPEN | Implement renderer selector | Gate: demonstrate the named result with reproducible evidence.
- 064 | OPEN | Add renderer negotiation | Gate: demonstrate the named result with reproducible evidence.
- 065 | OPEN | Compare native renderer feasibility | Gate: demonstrate the named result with reproducible evidence.
- 066 | OPEN | Measure cold start | Gate: demonstrate the named result with reproducible evidence.
- 067 | OPEN | Measure aggregate RSS | Gate: demonstrate the named result with reproducible evidence.
- 068 | OPEN | Measure idle CPU | Gate: demonstrate the named result with reproducible evidence.
- 069 | OPEN | Measure package plus prerequisites | Gate: demonstrate the named result with reproducible evidence.
- 070 | OPEN | Publish reproducible benchmark | Gate: demonstrate the named result with reproducible evidence.
## Platforms

- 071 | OPEN | Implement Linux packaging | Gate: demonstrate the named result with reproducible evidence.
- 072 | OPEN | Implement Windows packaging | Gate: demonstrate the named result with reproducible evidence.
- 073 | OPEN | Implement macOS packaging | Gate: demonstrate the named result with reproducible evidence.
- 074 | OPEN | Verify installer upgrade/uninstall | Gate: demonstrate the named result with reproducible evidence.
- 075 | OPEN | Android activity integration | Gate: demonstrate the named result with reproducible evidence.
- 076 | OPEN | Android lifecycle tests | Gate: demonstrate the named result with reproducible evidence.
- 077 | OPEN | iOS adapter | Gate: demonstrate the named result with reproducible evidence.
- 078 | OPEN | iOS simulator tests | Gate: demonstrate the named result with reproducible evidence.
- 079 | OPEN | Sign release manifests | Gate: demonstrate the named result with reproducible evidence.
- 080 | OPEN | Verify native releases | Gate: demonstrate the named result with reproducible evidence.
## Federation

- 081 | OPEN | Inventory public integration contracts | Gate: demonstrate the named result with reproducible evidence.
- 082 | OPEN | Define CPG package adapter | Gate: demonstrate the named result with reproducible evidence.
- 083 | OPEN | Verify CryPG-Signer contract | Gate: demonstrate the named result with reproducible evidence.
- 084 | OPEN | Implement signed CPG import | Gate: demonstrate the named result with reproducible evidence.
- 085 | OPEN | Connect CryoComponents via public API | Gate: demonstrate the named result with reproducible evidence.
- 086 | OPEN | Connect CryoSoftwareLibrary via public API | Gate: demonstrate the named result with reproducible evidence.
- 087 | OPEN | Implement SQLite storage | Gate: demonstrate the named result with reproducible evidence.
- 088 | OPEN | Implement network allowlist | Gate: demonstrate the named result with reproducible evidence.
- 089 | OPEN | Implement opt-in MCP adapter | Gate: demonstrate the named result with reproducible evidence.
- 090 | OPEN | Cross-repo integration tests | Gate: demonstrate the named result with reproducible evidence.
## Release

- 091 | ACCEPTED_WAVE03 | Create dependency lockfiles for native host | Gate: demonstrate the named result with reproducible evidence.
- 092 | OPEN | Generate complete SBOM | Gate: demonstrate the named result with reproducible evidence.
- 093 | OPEN | Audit dependencies and licenses | Gate: demonstrate the named result with reproducible evidence.
- 094 | OPEN | Add fuzz targets | Gate: demonstrate the named result with reproducible evidence.
- 095 | OPEN | Test updater rollback | Gate: demonstrate the named result with reproducible evidence.
- 096 | OPEN | Finalize German Masterclass | Gate: demonstrate the named result with reproducible evidence.
- 097 | OPEN | Finalize English Masterclass | Gate: demonstrate the named result with reproducible evidence.
- 098 | OPEN | Verify all target platforms | Gate: demonstrate the named result with reproducible evidence.
- 099 | OPEN | Complete independent acceptance review | Gate: demonstrate the named result with reproducible evidence.
- 100 | OPEN | Publish only with explicit release approval | Gate: demonstrate the named result with reproducible evidence.
