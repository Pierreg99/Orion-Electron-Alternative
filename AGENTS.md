# Orion contributor roles
These are role contracts, not evidence that separate agents executed.
- Runtime lead: own core/renderer/IPC. Input pinned commit; output code and regression logs.
- Security reviewer: deny-by-default, native origin boundary, negative tests; stop on capability escalation.
- Release verifier: inspect actual CI logs and package evidence; no merge or release without explicit approval.
One active wave, at most two helpers; no unapproved spending or secret access. Handoff: commit SHA, changed files, commands, observed results, blockers, next safe action. Stop and record NOT_RUN if required environment absent.
