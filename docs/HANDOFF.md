# ORION ULTRA – Master Handoff / Projektübergabe

**Snapshot date:** 2026-12-16  
**Repository:** Pierreg99/Orion-Electron-Alternative  
**Target baseline:** `6fb7d8490ad7ca6846e013d2535ab34db69fc1ab` (main merge of PR #7; this handoff is a documentation proposal based on it)  
**Last code head with CI:** `c055efe8ddbaffc046368ef81af268e2fc7b1635`  
**Status:** development preview, not production release.

## 1. Evidence ledger
| Scope | Revision / run | Evidence | State |
|---|---|---|---|
| Wave 05 core | 0974254e / [49736970404](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49736970404) | 45 Rust + 8 JS per Linux, Windows, macOS | PASS historical |
| Wave 05 native | 0974254e / [49736970360](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49736970360) | Windows, macOS, X11, Wayland; lock replay; DOM, CSP and navigation | PASS historical |
| Wave 06 core | c055efe8 / [49818731684](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49818731684) | 49 Rust (12+12+21+4), 8 JS per platform, exported C ABI and binary process probe | PASS |
| Wave 06 Windows | c055efe8 / [49818731635](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49818731635) / job 153494984864 | native build, protocol accepted, IPC, DOM, CSP, popup denial, navigation, lifecycle, OK | PASS |
| Wave 06 Linux | same run / job 153496081647 | X11 standard and interactive popup denial, CloseRequested, stopped WebView, interactive OK; Wayland standard smoke; locked replay | PASS |
| Wave 06 macOS | same run / job 153497551196 | job queued; no new successful native evidence asserted | QUEUED |
| OMEGA separate PR #6 | 2a1871b1a38342fbf9845b5df9580af72aa07c4f / [49796228010](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49796228010) | 49 Rust + 8 JS + 10 Python authenticated local IPC tests per platform | PASS, NOT MERGED |

CI job logs read directly. Core Wave 06 jobs: macOS 153494985815, Windows 153494986460, Linux 153494986618. PR #7 was merged at 2026-12-16T14:23:24Z before this handoff, during native CI; do not treat merge as proof of acceptance. Exact merge SHA is not separately CI-tested at snapshot. PR #6 remains draft and separate; no changes or merge authorized by this handoff.

## 2. Current architecture
Rust core + OMEGA binary wire/interop foundation; Wry/Tao desktop with WebView2, WKWebView and WebKitGTK; strictly separate resource resolver and browser IPC origin policy; native read-only ping/version, 64-byte wire cap, 8 attempts per fixed second, atomic fixed-slot host event budget. Studio is a bundled development UI. The host event budget does not constrain engine-internal transport queues. No privileged native commands, general Node compatibility, release packaging, or measured performance superiority.

## 3. Progress and risks
24 historical narrow gates accepted, 2 partial (017, 026), 74 open. Authoritative Astra register: [ROADMAP.md](ROADMAP.md); OMEGA 50-phase register is separate, not additive. Planned work: [ROADMAP-PLAN.md](ROADMAP-PLAN.md). Machine-readable checkpoint: [handoff.json](handoff.json).
P0: finish macOS Wave 06 verification if pending, preserve Linux X11 interactive evidence, extend trusted-gesture popup and native close checks to remaining engines (especially Wayland); verify hostile frame boundary and merged baseline with exact SHA. P1: per-window isolation and structured IPC schema, native compatibility, sandbox and WASM limits. P0 release blockers: licensing decision, SBOM, independent security audit, rollback and explicit authorization. Headless UI warnings are not evidence of hardware/accessibility acceptance.

## 4. Resume contract
1. Fetch main HEAD, open PRs and workflow jobs; if source SHA differs, review diff before proposing changes.
2. Preserve 49 Rust and 8 JS checks on all three platforms; distinguish separate OMEGA Python tests from main.
3. Finish Wave 07 acceptance before starting dependent desktop API work. Reproduce actual failures; no gate bypass.
4. Work in a feature branch and draft PR; at most two workstreams total, counting OMEGA. One bounded native job chain; no paid/custom runners or external API calls without approval. Use pinned lockfiles; no secrets or private context in commits.
5. Record exact SHA, job IDs, commands, exit codes, observed failures and remaining gates. No unchecked merge or release. Rollback by reverting the scoped feature commit in its own branch; never force-push main.

**DE:** Diese Übergabe ist ein reproduzierbarer Arbeitsstand, keine Freigabe zur Veröffentlichung. Erst CI-Nachweise vervollständigen, anschließend die priorisierten Phasen in begrenzten Etappen umsetzen. Keine automatischen Merges. Der OMEGA-Zweig bleibt getrennt.

**Handoff target:** Orion repository. No Codex-Environment checkout or receiving agent was invoked; this is a repository-local handoff, not proof of delegated execution.

## 5. Handover refresh — 2026-12-16
Linux job 153496081647 completed successfully. Actual markers: ORION_INTERACTIVE_READY, ORION_POPUP_DENIED, ORION_NATIVE_CLOSE_REQUEST, ORION_NATIVE_CLOSE_STOPPED, ORION_INTERACTIVE_SMOKE_OK. Both standard X11 and Weston Wayland returned ORION_NATIVE_SMOKE_OK; automatic popup callbacks remained unobserved, distinct from the successful trusted X11 gesture. macOS replay queued at refresh. Phases 017 and 026 remain partial because the broader cross-platform close/popup acceptance is incomplete. Keep 24 accepted / 2 partial / 74 open. No code change in this handoff refresh.
