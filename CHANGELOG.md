# Changelog
## 0.1.0-development – Wave 01
Added dependency-free Rust runtime source, bounded dispatcher, headless lifecycle, CLI, regression tests, native WebView prototype, read-only Studio, injected compatibility bridge, CI definitions, SVG identity, bilingual foundations and 100-phase register. See docs/EVIDENCE.md for actual verification.

## Wave 02 – native renderer
Added native Renderer implementation, bundled protocol, fixed read-only IPC, exact origin gate and bounded rate, GTK/X11 smoke workflow and eight additional core policy tests. Verification pending; see docs/WAVE-02.md.

## Wave 03 – native lock replay
Verified Wave 02 core and X11 logs, persisted the exact generated desktop lock, added bounded Wayland/Windows/macOS build and smoke checks, guarded smoke completion and script scheduling failure. See docs/WAVE-03.md; new head results pending.

## Wave 04 – stronger smoke and Windows diagnostics
Verified previous X11, Wayland and macOS native runs and Windows build; Windows runtime timed out. Added bounded per-view signal admission, six policy tests, DOM and browser-negative probes, startup/teardown diagnostics and independent watchdog. See docs/WAVE-04.md. New head pending.

## Wave 05 — isolated branch CI recovery
Detected independent OMEGA merge and dirty PR, verified 8 JS checks locally, added branch-head push CI with sequential native jobs and required native lifecycle probes, improved Windows timeout output/cleanup. No merged-tree or new Rust/native result claimed. See docs/WAVE-05.md.

## Astra / OMEGA reconciliation
Unify shared root APIs and preserve both CLI names, independent wire formats, original tests, locks and documentation. Restore PR CI, add four coexistence regression tests. See docs/MERGE-RECONCILIATION.md.

## Wave 05 repair – unified native regression
Fixed the source of Wry Send/Sync E0277 using atomically claimed event slots and synchronized proxy; added three regressions and bounded DOM retry, plus startup diagnostics. Prior PR #2 already merged; successor draft only. See docs/WAVE-05-REPAIR.md.
