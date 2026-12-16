# Wave 03 reconciliation: exported ABI and wire probe

Base 25ce0937c3d11a52a3a7d12c5b8a3edaa39e342f. Original PR #1 merged before this mission. Existing project-specific implementation preserved. Wave 02 CI successful on Linux, Windows, macOS (original job steps inspected). Latest historical project CI also successful; Orion native run 49736225646 failed, subsequent 49736970360 succeeded on all native smoke steps. No duplicate fix needed.

New: isolated cdylib wrapper around existing ABI version function, C header, bounded binary stdin/stdout probe, Python standard-library dynamic symbol and negative frame regression. Existing core unsafe-code policy unchanged. No pointers, network, shell, or privileged execution in wrapper. Test execution pending on new PR; local rustc/cargo unavailable. Cross-repository producer/consumer orchestration in Runtimes-OM. Native full IPC/auth, Android/iOS/WASM, installer and full platform acceptance remain open. No merge or paid service requested.

DE: Quellcode erweitert, Abnahme nur nach tatsächlichem CI-Nachweis. Phase 05/ABI partiell; alte Roadmap nicht pauschal abgehakt.
