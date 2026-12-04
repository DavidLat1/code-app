# Code App

Code App ist ein lokaler Session-Manager fuer Coding-Projekte. Die native Desktop-Oberflaeche zeigt Sessions mit Suche, Kennzahlen und Aktivitaet. Claude Code oder Codex lassen sich im jeweiligen Projektverzeichnis starten.

## Funktionen

- Sessions mit Name, Arbeitsordner, Beschreibung und Aktivitaetszeit verwalten.
- Sessions lokal im MessagePack-Format speichern.
- In der Oberflaeche suchen und Sessions auswaehlen.
- Claude Code oder Codex aus der ausgewaehlten Session starten.
- Sessions ueber die CLI erstellen, auflisten, anzeigen, loeschen, importieren und exportieren.
- Statistiken zu Sessions und ihren Metadaten anzeigen.

Die App zeichnet keine Agentenprompts, Antworten, Befehle, Tokens oder Datei-Aenderungen automatisch auf. Git, GitHub CLI, Docker, VS Code und Terminal sind noch nicht angebunden. Es gibt keine Cloud-Synchronisierung.

## Voraussetzungen

- Rust und Cargo mit Unterstuetzung fuer Edition 2024.
- Fuer Agent-Starts: `claude` oder `codex` muss installiert und im `PATH` verfuegbar sein.

## Bauen und starten

```bash
cargo build
cargo run
```

Release-Build:

```bash
cargo build --release
```

## CLI

```bash
cargo run -- --help
cargo run -- new --name "Web-App" --dir ./web-app --description "Projektarbeit"
cargo run -- list --detailed
cargo run -- show "Web-App"
cargo run -- start "Web-App" --agent codex
cargo run -- stats
cargo run -- export "Web-App" --output session.json
cargo run -- import session.json
cargo run -- delete "Web-App"
```

`start` unterstuetzt `claude` und `codex`. Die Standardauswahl ist `claude`; `CODE_APP_AGENT=codex` aendert den Standard. Ein explizites `--agent` hat Vorrang.

Beim `delete`-Befehl wird ohne `--force` nach einer Bestaetigung gefragt. Import und Export verwenden JSON; Sessions werden intern weiterhin als MessagePack gespeichert.

## Speicherung

Die Session-Datei `sessions.msgpack` liegt im plattformspezifischen Datenverzeichnis, das die Bibliothek `directories` fuer `CodeApp` ermittelt.
