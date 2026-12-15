# Wave 03 – verified baseline and platform replay
## Observed Wave 02
Code commit 42f24a934d75ddf7dbe741135b66e9b3ebc5e7df; PR #2 draft, main unchanged.
- Core run [49445071639](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49445071639), job 152204007026: 12 original + 8 native policy tests passed; offline locked core build, demo pong, Node bridge assertions 8.
- Native run [49445071747](https://github.com/Pierreg99/Orion-Electron-Alternative/actions/runs/49445071747), job 152204007809: GTK/WebKit dependencies installed; generated lock; locked native debug build succeeded (42.24 s); real X11/Xvfb smoke produced Ping, Version, Rejected, OK. Duplicate OK and duplicate grep output observed. AT-SPI and DRI3 warnings; no GPU or accessibility acceptance.
- Lock reconstructed from raw timestamped stdout between exact ORION_LOCK_BEGIN/END markers: 69605 ASCII bytes, 282 package entries including local packages; SHA-256 01254ebd8011c704f065e9e3db3a94a4ceaeaf6cd4f6fe7ed4a883cbe44ed57d exactly matches runner sha256sum. Independent JS SHA-256 implementation self-tested against standard abc digest. No dependency versions manually edited.
## New Wave 03 changes
- Persist generated lock; require --locked and no lock mutation in native CI. Linux checks exact hash.
- Smoke terminates once; fails if script evaluation cannot be scheduled, rather than silently accepting it. Marker uniqueness asserted. Does not verify DOM paint or async script completion.
- Standard public GitHub-hosted Linux, Windows and macOS jobs, bounded 18 min each, no custom/paid runner requested. Linux additionally starts isolated headless Weston, unsets DISPLAY, forces Wayland; platform smoke failures remain failures.
- Security scope: only read-only ping/version; no privileged IPC, no sandbox-disable flags. Origin/frame boundary, actual navigation/popup negative cases, queue bound beyond rate gate and independent audit remain open.
## Gates
Wave 02 acceptance (narrow Linux demonstration) 011, 012, 013, 020, 021 (policy definition), 022, 023 (single view ownership). Phase 017 is partial because close-event path not independently tested; 025 partial because fixed-window rate is not a full queue bound. Phase 091 awaits checked-in lock replay. Windows, macOS, Wayland gates await actual job logs. Prior baseline results remain separate from new head.
