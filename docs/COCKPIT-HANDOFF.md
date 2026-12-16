# Handoff / Entwicklungsübergabe

Task: OR-COCKPIT-20261216. Goal: docs navigation and evidence-preserving resume. Owner role: repository maintainer; next owner: core/CI reviewer (not assigned to an agent).

Source ref: `f4afaedceb50bbd8240f3209e28f355c76bdb567`. Target ref: [draft #8](https://github.com/Pierreg99/Orion-Electron-Alternative/pull/8), branch `astra/orion-master-handoff`; resolve final head from PR (self-referential commit hash intentionally omitted). Evidence ref: `2a1871b1a38342fbf9845b5df9580af72aa07c4f`, [CI](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49796228010).

Allowed paths: README.md, assets/cockpit/*.svg, docs/PROGRESS.md, docs/DELIVERY-PLAN.md, docs/COCKPIT-HANDOFF.md, docs/COCKPIT-HANDOVER.md, docs/COCKPIT-AUDIT.md. No source, dependency or workflow changes in this patch.

Acceptance: all six CTA destinations and assets exist; meaningful alt and text fallback; no executable SVG; source ref and evidence match; preserve prior instructions. Browser rendering and exact new head CI NOT_RUN unless separately evidenced. [Plan](DELIVERY-PLAN.md) · [Progress](PROGRESS.md).

Next: Native close/popup and hostile-frame evidence across engines; reconcile separate OMEGA IPC PR #6 before integration. Then window isolation, SDK, platform packaging. Before code work fetch current main and open PRs, inspect conflict/diff, preserve prior tests, use a bounded feature branch and draft PR. Rollback: revert documentation commit on its own branch (do not reset or force-push main). No merge, release or spending authorization implied.

DE: Übergabe ist dokumentiert; kein autonomer Empfänger oder externer Lauf behauptet.
