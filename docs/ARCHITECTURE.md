# ADR-001: layered native runtime
Baseline: 6eeffa6095ce0b71350f3c3dce426d767802debc (README only).
Decision: independent Rust core; native Wry/Tao prototype with fixed direct dependencies in a separate workspace. Core build needs no network. CEF would improve renderer consistency but carries distribution/security/size overhead; an independent native renderer would require substantially more engineering. Reconsider using benchmark evidence, not theoretical numbers.
Core renderer contract v1 is a Rust trait, not a stable binary ABI. Only Headless implements it currently. Desktop adapter is a standalone prototype, not yet wired to the trait or dispatcher. JS bridge accepts an injected transport and is not attached to the native WebView.
Trust: native command capabilities must be owned by the host, never renderer input. Only exact read-only commands currently exist. The demo exposes no native IPC or external content. Navigation filter is prototype hardening, not a proven origin boundary. Native origin, frame, popup and resource policy tests are required before enabling IPC.
References: https://docs.rs/wry/0.54.0/wry/ and https://docs.rs/tao/0.34.4/tao/
Benchmark gate: identical local app, cold start 30 trials, aggregate process RSS, CPU idle 60 seconds, installation bytes including prerequisites, platform/version recorded. No metrics collected.
