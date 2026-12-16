# ORION ULTRA – dependency-first delivery plan (76 remaining phases)

Snapshot: 2026-12-16, baseline `6fb7d8490ad7ca6846e013d2535ab34db69fc1ab`. The [100-phase register](ROADMAP.md) remains authoritative. This plan covers every remaining phase exactly once, with dependencies and acceptance gates. Wave numbers here are planning groups, not claims that work is implemented. No calendar estimate or guaranteed completion.

| Wave | Priority | Owner role (proposed) | Depends on | Phases | Acceptance |
|---|---|---|---|---|---|
| 07 | P0 | Native QA / security | CI snapshot | 017, 026, 024 | Preserve verified X11 interactive close/popup; finish macOS replay if pending, reproduce any actual failed steps; obtain native close and trusted popup evidence on remaining engines, structured schema allowlist and negative tests. CSP alone is not hostile frame isolation. |
| 08 | P1 | Desktop runtime | 7 | 018, 019, 031, 034, 035, 036, 037, 038 | Two independent windows with scoped permissions and close events; documented Electron subset, subscription disposal, menu/tray/dialog/clipboard opt-in tests. |
| 09 | P1 | Runtime security | 7, 8 | 027, 028, 029, 030, 094 | Capability handles, OS sandbox threat model and actual platform tests, update trust model, independent review and bounded fuzz regressions; no shell or unrestricted filesystem bridge. |
| 10 | P1 | Developer experience | 8, 9 | 039, 040, 041, 042, 043, 044, 045, 046, 047, 048, 049, 050 | Migration reference app; scaffold/dev/build/package path, Studio editor and logs, accessibility, inspector/profiler and reproducible E2E. |
| 11 | P1 | Plugin runtime | 9 | 051, 052, 053, 054, 055, 056, 057, 058, 059, 060 | Versioned manifest, bounded WASM runtime, fuel/memory limits, deny-by-default host imports, registry and adversarial tests. |
| 12 | P2 | Renderer engineering | 9, 10 | 061, 062, 063, 064, 065, 066, 067, 068, 069, 070 | CEF feasibility and license decision, renderer negotiation and reproducible cold-start/RSS/CPU/package measurements; do not claim superiority without data. |
| 13 | P1 | Platform release | 9, 10, 11 | 071, 072, 073, 074, 075, 076, 077, 078, 079, 080 | Platform-specific packages and upgrade/uninstall, real Android/iOS builds and lifecycle, signed manifests and native release checks. No distribution without license and release approval. |
| 14 | P2 | Federation | 9, 11 | 081, 082, 083, 084, 085, 086, 087, 088, 089, 090 | Inspect actual versioned contracts, signed package import, opt-in adapters and SQLite/network policy; cross-repo integration with no private data export. |
| 15 | P0 | Release assurance | 9, 10, 11, 12, 13, 14 | 092, 093, 095, 096, 097, 098, 099 | SBOM/license audit, updater rollback, DE/EN Masterclass, full target matrix and independent acceptance; no unresolved release blockers. |
| 16 | P0 | Maintainer approval | 15 | 100 | Explicit release approval only; publish nothing before authorization. |

## Detailed phase queue
### Wave 07 — Native QA / security
- 017: Implement window lifecycle events — IMPLEMENTED_UNVERIFIED
- 026: Add navigation and popup tests — IMPLEMENTED_UNVERIFIED
- 024: Validate structured payload schema — OPEN

### Wave 08 — Desktop runtime
- 018: Add multi-window routing — OPEN
- 019: Add native menus and tray — OPEN
- 031: Define Electron migration matrix — OPEN
- 034: Implement event subscriptions — OPEN
- 035: Implement app lifecycle facade — OPEN
- 036: Implement BrowserWindow subset — OPEN
- 037: Implement dialog adapter — OPEN
- 038: Implement clipboard adapter — OPEN

### Wave 09 — Runtime security
- 027: Add file capability handles — OPEN
- 028: Add OS sandbox — OPEN
- 029: Threat-model update path — OPEN
- 030: Independent security review — OPEN
- 094: Add fuzz targets — OPEN

### Wave 10 — Developer experience
- 039: Build migration tool — OPEN
- 040: Run reference Electron app migration — OPEN
- 041: Create project templates — OPEN
- 042: Implement CLI build command — OPEN
- 043: Implement CLI dev command — OPEN
- 044: Implement CLI package command — OPEN
- 045: Build Studio project editor — OPEN
- 046: Implement Studio logs — OPEN
- 047: Integrate inspector — OPEN
- 048: Add profiler export — OPEN
- 049: Accessibility review — OPEN
- 050: End-to-end developer workflow — OPEN

### Wave 11 — Plugin runtime
- 051: Define WASM manifest — OPEN
- 052: Validate manifest version — OPEN
- 053: Integrate bounded interpreter — OPEN
- 054: Enforce memory limit — OPEN
- 055: Enforce fuel limit — OPEN
- 056: Deny ambient filesystem — OPEN
- 057: Deny ambient network — OPEN
- 058: Version host SDK — OPEN
- 059: Implement plugin registry — OPEN
- 060: Adversarial plugin regression — OPEN

### Wave 12 — Renderer engineering
- 061: Prototype CEF adapter — OPEN
- 062: Check CEF licensing and distribution — OPEN
- 063: Implement renderer selector — OPEN
- 064: Add renderer negotiation — OPEN
- 065: Compare native renderer feasibility — OPEN
- 066: Measure cold start — OPEN
- 067: Measure aggregate RSS — OPEN
- 068: Measure idle CPU — OPEN
- 069: Measure package plus prerequisites — OPEN
- 070: Publish reproducible benchmark — OPEN

### Wave 13 — Platform release
- 071: Implement Linux packaging — OPEN
- 072: Implement Windows packaging — OPEN
- 073: Implement macOS packaging — OPEN
- 074: Verify installer upgrade/uninstall — OPEN
- 075: Android activity integration — OPEN
- 076: Android lifecycle tests — OPEN
- 077: iOS adapter — OPEN
- 078: iOS simulator tests — OPEN
- 079: Sign release manifests — OPEN
- 080: Verify native releases — OPEN

### Wave 14 — Federation
- 081: Inventory public integration contracts — OPEN
- 082: Define CPG package adapter — OPEN
- 083: Verify CryPG-Signer contract — OPEN
- 084: Implement signed CPG import — OPEN
- 085: Connect CryoComponents via public API — OPEN
- 086: Connect CryoSoftwareLibrary via public API — OPEN
- 087: Implement SQLite storage — OPEN
- 088: Implement network allowlist — OPEN
- 089: Implement opt-in MCP adapter — OPEN
- 090: Cross-repo integration tests — OPEN

### Wave 15 — Release assurance
- 092: Generate complete SBOM — OPEN
- 093: Audit dependencies and licenses — OPEN
- 095: Test updater rollback — OPEN
- 096: Finalize German Masterclass — OPEN
- 097: Finalize English Masterclass — OPEN
- 098: Verify all target platforms — OPEN
- 099: Complete independent acceptance review — OPEN

### Wave 16 — Maintainer approval
- 100: Publish only with explicit release approval — OPEN

## Execution policy
Critical path: 07 → 08 → 09 → 10/11 → 12/13/14 → 15 → 16. The owner roles describe responsibility, not active autonomous agents. At most two active workstreams including open OMEGA PR #6. Prefer sequential native runners; no additional paid capacity. Stop a wave after a failed gate, inspect logs and make one scoped repair; if evidence is missing mark BLOCKED/NOT_RUN. Check license and distribution feasibility before adopting CEF or producing distributable packages. Wave 09 independent review is provisional for the implemented security scope; final independent acceptance is Wave 15. No phase upgrades without actual evidence. All changes through draft PRs with a pinned baseline; no merges or releases without approval.

**DE:** Erst native Sicherheitsabnahme, dann Multi-Window und Kompatibilität, danach Sandbox, Entwicklerwerkzeuge, WASM, Rendering, Plattformpakete und Föderation. Abschluss erst nach vollständiger Sicherheits-/Lizenzprüfung und ausdrücklicher Freigabe.
