# 50 prioritized phases / 50 priorisierte Phasen

Status V = verified for the stated bounded scope; P = partial; A = authored, not tested; C = CI configured, not verified; O = open. No phase accepted without evidence. Sequence is dependency-first; only one bounded wave at a time.

| ID | Deliverable | Status | Acceptance evidence |
|---|---|---|---|
| OR-01 | Core baseline | V | Runnable core baseline demonstration and relevant positive/negative tests at pinned commit |
| OR-02 | Frame codec | V | Runnable frame codec demonstration and relevant positive/negative tests at pinned commit |
| OR-03 | Window spec validation | V | Runnable window spec validation demonstration and relevant positive/negative tests at pinned commit |
| OR-04 | Desktop CI | V | Successful Linux/Windows/macOS jobs at same commit |
| OR-05 | Protocol interoperability | V | Runnable protocol interoperability demonstration and relevant positive/negative tests at pinned commit |
| OR-06 | Window lifecycle state machine | V | Runnable window lifecycle state machine demonstration and relevant positive/negative tests at pinned commit |
| OR-07 | WebView2 host | O | Runnable webview2 host demonstration and relevant positive/negative tests at pinned commit |
| OR-08 | WebKitGTK host | O | Runnable webkitgtk host demonstration and relevant positive/negative tests at pinned commit |
| OR-09 | WKWebView macOS host | O | Runnable wkwebview macos host demonstration and relevant positive/negative tests at pinned commit |
| OR-10 | Android WebView host | O | Runnable android webview host demonstration and relevant positive/negative tests at pinned commit |
| OR-11 | iOS WKWebView host | O | Runnable ios wkwebview host demonstration and relevant positive/negative tests at pinned commit |
| OR-12 | WASM browser host | O | Runnable wasm browser host demonstration and relevant positive/negative tests at pinned commit |
| OR-13 | Navigation origin policy | O | Runnable navigation origin policy demonstration and relevant positive/negative tests at pinned commit |
| OR-14 | Asset canonical confinement | O | Runnable asset canonical confinement demonstration and relevant positive/negative tests at pinned commit |
| OR-15 | Symlink-safe asset open | O | Runnable symlink-safe asset open demonstration and relevant positive/negative tests at pinned commit |
| OR-16 | IPC request IDs | P | Runnable ipc request ids demonstration and relevant positive/negative tests at pinned commit |
| OR-17 | IPC authorization | P | Runnable ipc authorization demonstration and relevant positive/negative tests at pinned commit |
| OR-18 | IPC transport | P | Runnable ipc transport demonstration and relevant positive/negative tests at pinned commit |
| OR-19 | IPC cancellation | O | Runnable ipc cancellation demonstration and relevant positive/negative tests at pinned commit |
| OR-20 | Renderer API versioning | O | Runnable renderer api versioning demonstration and relevant positive/negative tests at pinned commit |
| OR-21 | Window events | O | Runnable window events demonstration and relevant positive/negative tests at pinned commit |
| OR-22 | Multi-window | O | Runnable multi-window demonstration and relevant positive/negative tests at pinned commit |
| OR-23 | Menus | O | Runnable menus demonstration and relevant positive/negative tests at pinned commit |
| OR-24 | Clipboard permission | O | Runnable clipboard permission demonstration and relevant positive/negative tests at pinned commit |
| OR-25 | Dialog permission | O | Runnable dialog permission demonstration and relevant positive/negative tests at pinned commit |
| OR-26 | File picker | O | Runnable file picker demonstration and relevant positive/negative tests at pinned commit |
| OR-27 | Accessibility tree | O | Runnable accessibility tree demonstration and relevant positive/negative tests at pinned commit |
| OR-28 | Keyboard navigation | O | Runnable keyboard navigation demonstration and relevant positive/negative tests at pinned commit |
| OR-29 | DPI scaling | O | Runnable dpi scaling demonstration and relevant positive/negative tests at pinned commit |
| OR-30 | Multi-monitor | O | Runnable multi-monitor demonstration and relevant positive/negative tests at pinned commit |
| OR-31 | GPU diagnostics | O | Runnable gpu diagnostics demonstration and relevant positive/negative tests at pinned commit |
| OR-32 | JS bridge | O | Runnable js bridge demonstration and relevant positive/negative tests at pinned commit |
| OR-33 | Electron API subset | O | Runnable electron api subset demonstration and relevant positive/negative tests at pinned commit |
| OR-34 | Node compatibility policy | O | Runnable node compatibility policy demonstration and relevant positive/negative tests at pinned commit |
| OR-35 | Plugin manifest | O | Runnable plugin manifest demonstration and relevant positive/negative tests at pinned commit |
| OR-36 | Plugin isolation | O | Runnable plugin isolation demonstration and relevant positive/negative tests at pinned commit |
| OR-37 | Rust SDK | O | Runnable rust sdk demonstration and relevant positive/negative tests at pinned commit |
| OR-38 | TypeScript SDK | O | Runnable typescript sdk demonstration and relevant positive/negative tests at pinned commit |
| OR-39 | CLI scaffolder | O | Runnable cli scaffolder demonstration and relevant positive/negative tests at pinned commit |
| OR-40 | Studio shell | O | Runnable studio shell demonstration and relevant positive/negative tests at pinned commit |
| OR-41 | Studio project editor | O | Runnable studio project editor demonstration and relevant positive/negative tests at pinned commit |
| OR-42 | Studio build manager | O | Runnable studio build manager demonstration and relevant positive/negative tests at pinned commit |
| OR-43 | Windows installer | O | Runnable windows installer demonstration and relevant positive/negative tests at pinned commit |
| OR-44 | Linux packages | O | Runnable linux packages demonstration and relevant positive/negative tests at pinned commit |
| OR-45 | macOS package | O | Runnable macos package demonstration and relevant positive/negative tests at pinned commit |
| OR-46 | Android APK | O | Runnable android apk demonstration and relevant positive/negative tests at pinned commit |
| OR-47 | iOS simulator package | O | Runnable ios simulator package demonstration and relevant positive/negative tests at pinned commit |
| OR-48 | WASM bundle | O | Runnable wasm bundle demonstration and relevant positive/negative tests at pinned commit |
| OR-49 | Benchmarks and security audit | O | Runnable benchmarks and security audit demonstration and relevant positive/negative tests at pinned commit |
| OR-50 | Release acceptance | O | Runnable release acceptance demonstration and relevant positive/negative tests at pinned commit |

Wave 03 evidence: run 49785027388, 49 Linux Rust tests; 3/3 desktop ABI jobs; 12/12 directed HELLO pairs in Runtime run 49785184817. V for core baseline, frame, desktop CI and HELLO interoperability only; full production/security/native coverage not implied. Wave 04 new SDK pending. Project-specific V limited to window validation/lifecycle or direct-child supervisor/header validation.
