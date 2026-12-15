# Wave 01 evidence
Date: 2026-12-15. Baseline main: 6eeffa6095ce0b71350f3c3dce426d767802debc, README only, no open PR or CI runs at inventory.
- Executed eight assertions against the JS bridge function in a JS isolate: 8/8 passed (two allowed channels, three denied inputs, no calls for denied inputs, invalid response, immutable API). Same function and checks are serialized into sdk files; Node module loading has not yet been executed.
- Rust compiler/Cargo unavailable in local environment (command lookup failed): 12 Rust tests authored, NOT_RUN locally. Core lockfile authored for zero external dependencies; CI must verify.
- Native prototype: NOT_RUN; direct versions fixed, transitive lockfile missing. Native workflow manual; no paid runners, no automatic provisioning outside that opt-in job.
- CI core results: NOT_RUN at authoring; inspect PR head's actual workflow job and logs. A queued job is not acceptance.
- No native GUI screenshot, package, sandbox, performance or independent audit evidence.
- No other repositories changed, no private content imported, no merge or release.
