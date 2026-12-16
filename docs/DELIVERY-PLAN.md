# Delivery plan / Umsetzungsplan

Source: `f4afaedceb50bbd8240f3209e28f355c76bdb567`; authoritative phase IDs in [ROADMAP-50](ROADMAP-50.md). Separate [Orion delivery plan](ROADMAP-PLAN.md) remains authoritative for its 100 phases. No guaranteed completion dates.

| Priority | Stage | Gate |
|---|---|---|
| P0 | Reconcile source, branch and evidence | exact SHA and actual job logs, no duplicate tasks |
| P0 | Native close/popup and hostile-frame evidence across engines; reconcile separate OMEGA IPC PR #6 before integration. Then window isolation, SDK, platform packaging. | bounded implementation and positive/negative regression |
| P1 | Platform adapter and SDK | native execution on declared target; threat model and capability denial |
| P1 | Studio / developer tools | reproducible functional smoke, accessibility checks |
| P2 | Portable and signed release packages | clean install, upgrade, uninstall, rollback, SBOM/license and explicit approval |

Dependency order: evidence → security → adapter/SDK → studio → packaging → release approval. Maximum two active development tasks across federation; stop on failed or unavailable gate. No unauthorized cost or merges. Owner roles: maintainer, core lead, verification reviewer (proposed, not invoked agents).

DE: Sicherheits- und CI-Abnahme zuerst; anschließend native Adapter, SDK, Studio und Installer.
