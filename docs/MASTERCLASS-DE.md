# Orion Masterclass – DE (Grundlagen)
1. Starte mit cargo test --locked --offline. Das Core-Paket besitzt keine Fremdabhängigkeiten.
2. cargo run --locked --offline -- demo startet den Headless-Lifecycle, sendet einen erlaubten Ping und beendet ihn.
3. cargo run --locked --offline -- invoke v1:app.version demonstriert einen exakten, versionsgebundenen Befehl. Unbekannte Befehle und übergroße Eingaben werden abgelehnt.
4. node sdk/bridge.test.mjs prüft die injizierte JS-Bridge. Sie besitzt keine echte Electron- oder native IPC-Verbindung.
5. Native UI: cargo run --manifest-path desktop/Cargo.toml; erst Plattformabhängigkeiten prüfen. GUI- und Sicherheitsnachweise bleiben offen.
6. Erweitere Capability-Regeln niemals durch ungeprüfte Renderer-Eingaben. Erst Negativtests, dann Freigabe.
7. Nutze ROADMAP.md für die 100 Phasen und EVIDENCE.md für tatsächliche Ergebnisse. Keine Freigabe ohne nachgewiesene Tests.
