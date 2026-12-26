<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Deutsch** · [Français](README.fr.md)

<a href="https://wnzai.github.io/magpie-rust/?lang=de">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**6.7-MiB-Sicherheitsgurt für API-Key-Agenten.**

<a href="https://wnzai.github.io/magpie-rust/?lang=de">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — 6.7-MiB-Sicherheitsgurt für API-Key-Agenten: 17× kleiner, 4.6 MiB RAM, +61 µs p50, 429-Failover und Handy-Not-Aus" />
</picture>
</a>

### **2 Uhr nachts: Claude Code bleibt an einem `429` hängen — oder eine Agenten-Schleife verbrennt über Nacht deine API-Rechnung.**

**Magpie-Rust ist der `6.7 MiB` reine Rust-Sicherheitsgurt für API-Key-Agenten** (**17× kleiner**, `4.6 MiB` Leerlauf-RAM, `+61 µs` p50). Starte `magpie-rust setup`, um Claude Code, Codex, OpenCode oder Gemini CLI mit `429`- & `usage`-Routing, In-Memory-Datenschutz, Kostentracking, `5xx`-Doppelabrechnungsschutz und Handy-Not-Aus zu verbinden.

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.3) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.3.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 Website](https://wnzai.github.io/magpie-rust/?lang=de)** · **[🕹️ Live-Demo](https://wnzai.github.io/magpie-rust/?lang=de#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-android-v0.12.3-vc37-release.apk)** · **[⭐ Star](https://github.com/wnzai/magpie-rust)**

**[Ohne Installation testen](https://wnzai.github.io/magpie-rust/#live-demo) · [Erster Start und Warnungen](docs/first-run.md)**

```sh
brew install wnzai/tap/magpie-rust
# oder: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.3/scripts/install.sh | sh -s -- v0.12.3
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=de#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Interaktive Bühne von Magpie-Rust (simuliert): Agenten an provider/model gebunden, Gruppen-Failover bei 429, Profilwechsel, Kontingentbalken, Schleifensperre und Handy-PAUSE-Taste." />
</picture>
</a>

<sub>Simulierte Demo der Website-Bühne (keine lokale Verbindung, keine kostenpflichtigen Aufrufe) — <a href="https://wnzai.github.io/magpie-rust/?lang=de#live-demo">live im Browser ausprobieren ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="Agenten → magpie-rust auf 127.0.0.1:8787 → Provider-Pool mit 429-Failover, OpenAI ↔ Anthropic-Brücke und Handy-Not-Aus." width="960" />
</picture>

</div>

### Warum Magpie-Rust?

| Kriterium | 🦀 **Magpie-Rust (`v0.12.3`)** | 🐦 **[Magpie](https://github.com/yetone/magpie) (`v0.1.7254`)** | 😵 **Direkte API-Keys** |
| :--- | :--- | :--- | :--- |
| **Abo-Anmeldung (ChatGPT Pro / Claude Max)** | `auth import` + Abo-Passthrough (derselbe Agent nutzt sein eigenes Abo + Gurt + `429`-Fallback auf API-Key) | ✅ Abo-Sharing über Agenten | ❌ |
| **CLI-Binary (macOS arm64)** | **`6.7 MiB`** reines Rust (**17× kleiner**) | `111.1 MiB` Go-Binary | — |
| **Desktop-Installer (macOS)** | **`6.1 MiB`** Tauri-2-DMG (**7,4× kleiner**) | `44.5 MiB` DMG | — |
| **RAM Leerlauf / Last** | **`4.6 MiB`** Leerlauf · **`5.6 MiB`** Last | Go-Runtime + GUI | — |
| **Zusätzliche p50-Latenz** | **`+61 µs`** JSON · **`+91 µs`** SSE (Apple M5) | Lokaler Go-Proxy | `0 µs` |
| **CLI-Befehle im Magpie-Stil** | ✅ `claude`/`codex`/`opencode`/`gemini`, `group`, `save`/`use`, `quota` | ✅ Nativ | ❌ Handarbeit |
| **Echtes Claude Code & Codex 0.179.0** | ✅ Verifiziert in [`tests/clients.rs`](tests/clients.rs) | ✅ Nativ | Nur native API |
| **`429`-Failover & Protokoll-Bridge** | ✅ Auto-Hop + fail-closed OpenAI ↔ Anthropic | ✅ Integriert | ❌ Stopp bei `429` |
| **`5xx`-Schutz vor Doppelabrechnung** | ✅ Standardmäßig sicher (`Idempotency-Key` / `--failover-on-5xx`) | Standard-Retry | ❌ Client-abhängig |
| **Task-Anti-Loop-Budgets** | ✅ Lokales `HTTP 400` + Duplikat-Fenster (`X-Magpie-Task-Id`) | ❌ Nicht enthalten | ❌ Stille Kostenfalle |
| **Handy-Not-Aus** | ✅ LAN-HTTPS-PWA + `~80 KiB` signierte APK → `HTTP 503` | ❌ Nicht enthalten | ❌ Kein Fern-Not-Aus |
| **Bytegenaues Config-Restore** | ✅ Verlustfreies `.magpie-rust.bak` (liest auch `.magpie-rust.bak`) | Überschreiben | ❌ Manuelle Backups |
| **Datenschutz-Anonymisierung** | ✅ `magpie-rust privacy on` (stabile Platzhalter, JSON/SSE/Bridge, nur im RAM) | ✅ Integriert | ❌ Klartext gesendet |
| **Kostenstatistik** | ✅ Integrierte Preistabelle + `price set`, USD-Spalte in `quota` | ✅ Integriert | ❌ Manuell prüfen |
| **`usage`-Routing** | ✅ `failover` / `round-robin` / `usage` (geringste Nutzung zuerst) | ✅ Integriert | ❌ Manuelles Wechseln |
| **LAN-Freigabe + Quotas pro Aufrufer** | ✅ `magpie-rust share on` + `key add` (SHA-256-Hashes, Tages-/Monatslimits → `429`, `/api/status` geschützt) | ✅ Integriert | ❌ Rohe API-Keys teilen |
| **`pace`-Routing** | ✅ `routing=pace` (`Restkontingent / Zeit_bis_Reset` per `--quota-limit` & `--quota-reset`) | ✅ Integriert | ❌ Manuelles Wechseln |
| **Für wen gedacht (Who it's for)** | API-Key-, Coding-Plan- (GLM / Kimi / DeepSeek) & Local-Model-Nutzer, die einen winzigen Gurt gegen `429`-Stopps & Kostenschleifen suchen | Nutzer, die eingeloggte ChatGPT Pro / Claude Max / Copilot Abos bündeln | Einzelner Key, manuelle Nutzung |

<sub>**Reproduzierbare Quellen:** Dateigrößen aus `gh release view v0.12.3` und `gh api repos/yetone/magpie/releases/latest` (`v0.1.7254`); Latenz & RSS aus dem lokalen `v0.5.0`-Mock auf Apple M5 (`cargo run --release --locked --example overhead -- target/release/magpie-rust`).</sub>

> **Einsatzbereich & Passthrough:** Gebaut für API-Keys, Key-basierte Coding-Plans (GLM, Kimi, DeepSeek usw.) und lokale Modelle — plus **Same-Agent-Abo-Passthrough** (`magpie-rust claude passthrough`) mit Anti-Loop-Budgets, Handy-Not-Aus und optionalem `429`-Fallback.
>
> Importiere OAuth-Zugangsdaten aus einer angemeldeten CLI mit `magpie-rust auth import codex` (auch `claude` oder `gemini`). Die Tokens liegen in `~/.config/magpie-rust/magpie.json` (Unix-Modus 0600). Prüfe den Status mit `magpie-rust auth status` und wähle ein Modell für dein Konto, etwa `magpie-rust codex codex-oauth/gpt-5.6-luna`.

### Installation in einer Zeile

```sh
brew install wnzai/tap/magpie-rust
# oder: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
# Konten hinzufügen (Schlüssel nur in Umgebungsvariablen)
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# eine Failover-Gruppe über Tarife hinweg
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# Agenten zuweisen, Szene speichern
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# starten, prüfen, Nutzungsprotokoll lesen
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

macOS arm64 / Linux x86_64. Das Skript prüft die `.sha256` und installiert `magpie-rust` (plus kompatiblen Alias `magpie-rust`) nach `~/.local/bin`. Windows: `.zip` aus den Releases laden.

### 🤖 Oder lass deinen KI-Agenten ran

> Installiere magpie-rust von github.com/wnzai/magpie-rust (per `brew install wnzai/tap/magpie-rust` oder verifiziertem Skript), füge meine Provider mit `magpie-rust provider add` hinzu, lege eine Failover-Gruppe an, weise meinen Agenten mit `magpie-rust claude group/<name>` zu, starte `magpie-rust up` und `magpie-rust doctor` und zeige `magpie-rust quota`, ohne eine kostenpflichtige Anfrage zu senden.

### Downloads (v0.12.3)

| macOS | Windows | Linux | Android-Not-Aus |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-android-v0.12.3-vc37-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/SHA256SUMS.txt) |

> [!TIP]
> **macOS ohne Quarantäne installieren (direkt per Doppelklick öffnen):** `curl` setzt kein Quarantäne-Attribut:
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.3/scripts/install.sh | sh -s -- --desktop v0.12.3
> ```
> Falls du das `.dmg` im Browser geladen hast (ad-hoc signiert, nicht Apple-notarisiert): Unter **macOS 15+** einmal öffnen und unter **Systemeinstellungen → Datenschutz & Sicherheit → Dennoch öffnen** freigeben (macOS 11–14: Rechtsklick → Öffnen).

> [!NOTE]
> **Ehrliches Kleingedrucktes:** Website-Bühne, GIFs und Screenshots nutzen simulierte bzw. Mock-Daten und greifen nie auf deinen Rechner zu. Ältere `MAGPIE_RUST_*`-Variablen, `X-Magpie-Task-Id`, `.magpie-rust.bak` und der `magpie-rust`-Alias bleiben kompatibel.

## Warum weniger Funktionen als bei [Magpie](https://github.com/yetone/magpie)?

Magpie-Rust reicht Modellnamen und /v1/models unverändert durch. Ein eigener, potenziell veralteter Katalog, Plugin-Marktplatz, MCP Hub und automatische Klassifizierung entfallen. Eine API genügt, bei Bedarf lassen sich Protokolle trennen.

Desktop und CLI verwenden dieselbe Einrichtung. Schließe zuerst die Clients. Pro Datei entstehen eine Sicherung .magpie-rust.bak und eine Markierung .magpie-rust.json. Beim Trennen wird das Original bytegenau wiederhergestellt oder die neue Datei entfernt. Spätere Änderungen musst du manuell zusammenführen. doctor prüft Port, TCP-Latenz und Clientkonfiguration. --home DIR isoliert den Test.

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | Umgebungsvariable | API |
| --- | --- | --- |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | Eigener Schlüssel nur für Anthropic (nur CLI/Umgebung, nie in `magpie-rust.env`) |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | Eigener Schlüssel nur für OpenAI (nur CLI/Umgebung, nie in `magpie-rust.env`) |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | Erlaubt POST-Failover bei nicht-leerem `Idempotency-Key` |

Wechsel in Reihenfolge nur bei Verbindungsfehler, Zeitüberschreitung, HTTP 429/5xx oder ausdrücklich erschöpftem Kontingent (402/422). Kein Wechsel bei leerem HTTP 200 oder nach Streambeginn. Trotz Zeitüberschreitung kann die erste Anfrage verarbeitet worden sein. **Nur vertrauenswürdige Ziele eintragen. Jeder angefragte Server erhält den ursprünglichen Inhalt und Authorization oder x-api-key. Keine Telemetrie.** Nach dem POST-Versand erfordert der Wechsel --shared-idempotency und gemeinsame Deduplizierung per Idempotency-Key bei vertrauenswürdigen Zielen.

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [Hinweise zu v0.12.3](docs/releases/v0.12.3.md) (bidirektionales Chat ↔ Messages & zustandsloses Responses-Bridge, SSE-Prüfung, sicheres 503-Failover und signiertes Android-APK)


- **Budgets** — Begrenzt die Größe des Anfragekörpers sowie Gesamtbytes und Anfragen pro X-Magpie-Task-Id. HTTP 400 nennt in error.message die anzupassende Option und liefert reason, estimate und limit.
- **Duplikaterkennung** — Stimmen Methode, Pfad, Abfrage, Zugangsdaten, Aufgabe und Inhalt überein, blockiert Magpie-Rust weitere Anfragen über dem Limit im Zeitfenster vor der Weiterleitung (duplicate_request).
- **JSON / SSE** — Die Bytereihenfolge bleibt bei JSON und SSE erhalten. Ein Abschluss mit tool_calls ohne Tool-Deltas oder ein Verbindungsabbruch beendet den Stream mit einem Fehler. Laufende Streams werden nie erneut gestartet.

> Budgets zählen Anfragen und Bytes des Anfragekörpers. Ausgabebytes und gemeldete Tokens dienen nur der Statistik. Schätzwerte geben weder Kosten noch Einsparungen an. Beim Neustart wird der Speicher geleert. Maximal 4096 Aufgaben und 4096 aktive Hashwerte. Keine integrierte Authentifizierung oder Lastverteilung.



<a id="start"></a>

## Schnellstart

### 1. Installation

Linux x86_64 · macOS arm64 — Das Skript prüft die neueste Version anhand von .sha256 und installiert sie in ~/.local/bin.

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
magpie-rust --version
```

Füge bei Bedarf `~/.local/bin` mit der angezeigten Zeile `export PATH=...` hinzu. Für eine feste Version nutze `... | sh -s -- v0.12.3`

Windows x86_64 — Lade ZIP und .sha256 herunter und prüfe die Datei mit Get-FileHash. [Bereitstellung](docs/deployment.md#install-a-github-release)

Mit stabilem Rust und Cargo aus dem Quellcode bauen — `cargo install --locked --git https://github.com/wnzai/magpie-rust`

### 2. Einrichten und starten

```sh
magpie-rust init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
magpie-rust serve
```

`magpie-rust init` schreibt `~/.config/magpie-rust/magpie-rust.env`, das Codex-Profil und die OpenCode-Konfiguration ins gleiche Verzeichnis und zeigt die nächsten Schritte. Lass `/v1` an der Basis-URL weg, da Clients bereits `/v1/...` senden. `magpie-rust serve` schreibt pro Anfrage eine JSON-Zeile auf stderr.

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz meldet 200 ok, wenn das Gateway läuft. Zielserver und Zugangsdaten werden nicht geprüft.

Magpie-Rust reicht Modellnamen und /v1/models unverändert durch. Ein eigener, potenziell veralteter Katalog, Plugin-Marktplatz, MCP Hub und automatische Klassifizierung entfallen. Eine API genügt, bei Bedarf lassen sich Protokolle trennen.



### 3. Clients verbinden

Nur vertrauenswürdige Ziele eintragen. Jeder angefragte Server erhält den ursprünglichen Inhalt und Authorization oder x-api-key. Keine Telemetrie.

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

Kopiere das erzeugte Profil in das Konfigurationsverzeichnis von Codex.

```sh
cp ~/.config/magpie-rust/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/magpie-rust.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile magpie-rust
```

`codex.config.toml`

```toml
model = "gpt-5.5"
model_provider = "magpie-rust"

[model_providers.magpie-rust]
name = "Magpie-Rust"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`)

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/magpie-rust/opencode.json opencode
```

Alternativ kannst du `provider.magpie-rust` in die `opencode.json` des Projekts übernehmen.

```json
{
  "$schema": "https://opencode.ai/config.json",
  "provider": {
    "magpie-rust": {
      "npm": "@ai-sdk/openai-compatible",
      "name": "Magpie-Rust",
      "options": { "baseURL": "http://127.0.0.1:8787/v1", "apiKey": "{env:OPENAI_API_KEY}" },
      "models": { "gpt-5.5": { "name": "gpt-5.5" } }
    }
  },
  "model": "magpie-rust/gpt-5.5"
}
```

Wähle mit `magpie-rust init --model <name>` ein am Ziel verfügbares Modell für Codex und OpenCode. Für jede Version wurde ein Streaming-Durchlauf mit Werkzeugaufruf gegen einen lokalen Testserver geprüft.

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### Aufgabenbudgets

`X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` — ID und Zugangsdaten trennen Aufgaben voneinander. Auch ohne ID gelten Größenlimit und Duplikaterkennung. Sende den Header nur einmal.

| CLI | X-Magpie-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

### Docker

Compose bindet nur an die Loopback-Adresse des Hosts (127.0.0.1:8787). Wähle ein vom Container erreichbares Ziel. Richte vor externem Zugriff Authentifizierung und TLS ein.

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
MAGPIE_RUST_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[Bereitstellung](docs/deployment.md) · [Unterstützte Plattformen](docs/support-matrix.md) · [Architektur](docs/architecture.md)

<a id="desktop"></a>

## Magpie-Rust Desktop

[`app/`](app/) — Die Tauri-2-App startet und stoppt dieselbe magpie-rust-Binärdatei und schreibt die Konfiguration wie magpie-rust init. Du kannst Clientbefehle kopieren, Budgets und Zeitfenster ändern. Die Übersicht ruft jede Sekunde über GET /api/status Aufgabenbudgets, Erreichbarkeit, p50/p99-Latenz und letzte Anfragen ab. Blockierte Anfragen erscheinen rot mit Begründung. Das Design folgt dem System, die Kopfzeile bietet acht Sprachen.

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Magpie-Rust Desktop v0.12.3, echte Oberfläche mit Mock-Statusdaten (kein kostenpflichtiger Live-Lauf): reversible Client-Anbindung, Failover-Verlauf, Aufgabenbudgets und lokal blockierte Anfragen." width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="Handy-Not-Aus: neue Anfragen direkt vom Smartphone pausieren (mock.local)" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust Desktop v0.12.3, echte Oberfläche mit Mock-Statusdaten (kein kostenpflichtiger Live-Lauf): reversible Client-Anbindung, Failover-Verlauf, Aufgabenbudgets und lokal blockierte Anfragen.</sub>

[Magpie-Rust Desktop v0.12.3](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.3) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

Die Installationspakete sind nicht signiert. macOS Gatekeeper und Windows SmartScreen können Warnungen anzeigen.

### Lokal bauen

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — Beide prüfen die Oberfläche ohne Fenster, die Aufnahmen nutzen Chrome im Headless-Modus mit Testdaten. In `app/src-tauri` prüft `cargo test` Initialisierung, Start, Status und Stopp der echten Binärdatei.

### `GET /api/status`

Client und `Host` müssen Loopback-Adressen verwenden, sonst folgt `403` zum Schutz vor DNS-Rebinding. Ohne Schlüssel, Inhalte, Abfrageparameter oder Modelltext. TCP-Prüfung alle 10 s, Latenz nur für weitergeleitete Anfragen, Verlauf der letzten 200.

- `version`, `uptime_s`, `config` (`listen`, `upstream`, Budgets)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`
- `providers`, `groups`, `profiles`, `active_profile`, `agent_routes`, `gate`, `usage_ledger` → Provider-Pool, Failover-Gruppen, Profile, Agenten-Routen, Handy-Schalter und Nutzungsprotokoll (nie API-Schlüssel)

<a id="help"></a>

## Fehlerbehebung

Bei 429 vermuten Clients eine Ratenbegrenzung, wiederholen Anfragen oder verbergen den Grund. Deshalb antwortet Magpie-Rust bei Ablehnung mit 400. `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | Ursache und Lösung |
| --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | Konfiguration fehlt. `magpie-rust init --upstream <URL>` · `MAGPIE_RUST_UPSTREAM` |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | Port belegt. Beende den anderen Prozess oder ändere Port und Client-URL. `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | Entferne das abschließende `/v1`. `--upstream` |
| `upstream_unreachable` · stderr → `502 Magpie-Rust: could not connect to the upstream ...` | Starte den Zielserver oder korrigiere die URL. Für weitere Versuche `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | Kürze den Verlauf oder erhöhe das Limit (erste Claude-Code-Anfrage ≈ 90 KB). `--max-request-bytes` ≤ 64 MiB |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | Budget verbraucht. Verwende eine neue ID oder erhöhe die Limits. `X-Magpie-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | Vier identische Anfragen in 2 s. Prüfe die Wiederholungsschleife, erhöhe das Limit oder deaktiviere die Prüfung. `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | Prüfe Wert und Anzahl der Header. `X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## Messwerte

Apple M5 mit sofort antwortendem lokalem Testserver, ohne Modelllaufzeit. Die Grafik zeigt den Ablauf schematisch. Median aus drei Läufen im Release-Modus, direkt oder über Magpie-Rust zum Testserver im selben Prozess. Pro SSE-Ereignis ein eigener Chunk.

Apple M5 (10 Kerne) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.12.3 ↗](docs/releases/v0.12.3.md#local-verification)

| API | p50 Direkt | p50 Magpie-Rust | p99 Direkt | p99 Magpie-Rust | Durchsatz (Direkt) | Durchsatz (Magpie-Rust) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Mit Standardwerten 200 Anfragen zum Aufwärmen, danach 2000 nacheinander. Durchsatz mit 32 parallelen Verbindungen über 5 s ohne Duplikatprüfung, da sonst über 4096 verschiedene Inhalte in 2 s (etwa 2000/s) abgelehnt werden. `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.6 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## Einstellungen

Priorität in absteigender Reihenfolge — CLI → `MAGPIE_RUST_*` → `$MAGPIE_RUST_CONFIG` (`~/.config/magpie-rust/magpie-rust.env`, `KEY=VALUE`) · `magpie-rust serve --help`

| Option | Umgebungsvariable | Standardwert |
| --- | --- | --- |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | erforderlich |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000 (0 deaktiviert) |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |

## Datenschutz und Grenzen

- Die JSON-Protokolle auf stderr (request, response_usage) enthalten weder Abfrageparameter, Inhalte, Prompts oder Modelltext noch Zugangsdaten oder ursprüngliche Aufgaben-IDs.
- Wechsel in Reihenfolge nur bei Verbindungsfehler, Zeitüberschreitung, HTTP 429/5xx oder ausdrücklich erschöpftem Kontingent (402/422). Kein Wechsel bei leerem HTTP 200 oder nach Streambeginn. Trotz Zeitüberschreitung kann die erste Anfrage verarbeitet worden sein. Nach dem POST-Versand erfordert der Wechsel --shared-idempotency und gemeinsame Deduplizierung per Idempotency-Key bei vertrauenswürdigen Zielen.
- Die Nutzungsanalyse liest bis zu 1 MiB unkomprimiertes JSON. SSE-Ereignisse dürfen höchstens 1 MiB groß sein. Komprimiertes SSE führt zu unsupported_sse_encoding.
- HTTP → `x-magpie-estimate-bytes`, `x-magpie-limit-bytes` · `X-Magpie-Task-Id` → `x-magpie-task-requests`, `x-magpie-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## Tests

```sh
cargo test --offline --locked
```

Nach Installation der Abhängigkeiten spielen lokale Tests echte Clientanfragen ohne Modell und Internetzugang nach. [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## Statische Website und Erzeugung der Grafiken

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

Keine externen Schriftarten, externen Skripte oder Tracker.

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

- `python3 scripts/brand/hero.py`
- `python3 assets/brand/src/build.py` ([assets/brand](assets/brand/README.md))
- `python3 -I scripts/brand/demo.py target/release/magpie-rust assets/demo.svg`

## Häufige Fragen (FAQ)

<details>
<summary><strong>Beschädigt oder überschreibt <code>magpie-rust connect</code> meine Claude-Code-, Codex- oder OpenCode-Konfiguration? Wie stelle ich sie wieder her?</strong></summary>

Nein. Vor jeder Änderung erstellt `magpie-rust connect` eine verlustfreie `.magpie-rust.bak`-Sicherung samt `.magpie-rust.json`-Markierung (Clients vorher schließen). `magpie-rust disconnect all` stellt die Originaldateien bytegenau wieder her oder entfernt neu angelegte Dateien. Falls du die Datei später manuell bearbeitet hast, warnt Magpie-Rust statt deine Änderungen zu überschreiben.

</details>

<details>
<summary><strong>Vermischen oder leaken die OpenAI ↔ Anthropic-Brücke oder das 503-Failover meine API-Schlüssel?</strong></summary>

Niemals. Routen im selben Protokoll reichen deinen ursprünglichen `Authorization`- oder `x-api-key`-Header unverändert an den passenden Upstream durch. Protokollübergreifende Brücken (`/bridge/v1/*`) und `503`-Failover senden die Zugangsdaten eines Anbieters **niemals** an einen anderen Anbieter und verlangen separate Schlüssel über `--anthropic-api-key` (`MAGPIE_RUST_ANTHROPIC_API_KEY`) oder `--openai-api-key` (`MAGPIE_RUST_OPENAI_API_KEY`) ausschließlich per CLI/Umgebungsvariable. Schlüssel landen nie in `magpie-rust.env`, `/api/status` oder stderr-Protokollen.

</details>

<details>
<summary><strong>Braucht der Handy-Not-Aus einen Cloud-Server oder ein Benutzerkonto?</strong></summary>

Nein, er läuft rein im lokalen LAN über HTTPS (`companion.py` auf `:9443`) mit einem vom Smartphone vertrauten lokalen Zertifikat und einem einmaligen QR-Code oder Link (24-Stunden-`HttpOnly`-Sitzung, keine Anbieter-Schlüssel auf dem Smartphone). Das Gateway selbst bleibt auf `127.0.0.1:8787` gebunden, und der Companion ist standardmäßig schreibgeschützt, solange `--control-dir` nicht ausdrücklich aktiviert wird.

</details>

<details>
<summary><strong>Warum bleibt Magpie-Rust deutlich schlanker als Magpie?</strong></summary>

Magpie-Rust konzentriert sich auf eine `6.7 MiB` große reine Rust-Schutzschicht (`4.6 MiB` RAM im Leerlauf, `+61 µs` JSON p50), die Upstream-Modell-IDs und `/v1/models` unverändert durchreicht. Bewusst entfallen ein veraltender Modellkatalog, Plugin-Marktplatz, MCP Hub und automatische Klassifizierer – weniger Komplexität, weniger Fehlerquellen.

</details>

<details>
<summary><strong>Warum liefern lokale Blockierungen HTTP 400 statt 429?</strong></summary>

Claude Code, Codex und OpenCode deuten `429` als temporäres Upstream-Ratenlimit und wiederholen die Anfrage oder blenden den Grund aus. HTTP `400` mit `x-should-retry: false` stoppt die Schleife sofort und nennt den genauen Parameter zum Anpassen. Binärname (`magpie-rust`), Konfigurationsordner (`~/.config/magpie-rust/`) und `.magpie-rust.bak` sind einheitlich benannt, und ältere Installationen werden beim ersten Start automatisch migriert.

</details>

## Dokumentation

| Dokument | Inhalt |
| --- | --- |
| [Release Notes (`v0.12.3`)](docs/releases/v0.12.3.md) | Bidirektionale Brücken, Responses-SSE-Prüfungen, sicheres 503-Failover und signierte Android-APK |
| [Änderungsprotokoll (`CHANGELOG`)](CHANGELOG.md) | Vollständige Versionshistorie |
| [Architektur](docs/architecture.md) | Anfragefluss, Leitplanken, Brückengrenzen und Pause-Gate |
| [Deployment-Leitfaden](docs/deployment.md) | Vorkompilierte Binärdateien, Docker Compose, Health Checks und Isolation |
| [Support-Matrix](docs/support-matrix.md) | Geprüfte Plattformen, Client-Versionen und Funktionsabdeckung |
| [Android-Signierung](mobile/android/SIGNING.md) | Offline-APK-Signierung, fixierter Zertifikats-Fingerabdruck und Prüfsummen |
| [Sicherheitsrichtlinie](SECURITY.md) | Bedrohungsmodell, Zugangsdaten-Grenzen und Meldung von Schwachstellen |
| [Beitragsleitfaden](CONTRIBUTING.md) | Entwicklungsablauf, Code-Konventionen und PR-Checkliste |

## Mitwirken & Community

Beiträge sind herzlich willkommen – ob neue Anbindungsadapter für weitere KI-Coding-Clients, zusätzliche Randfalltests für Protokollübersetzung und SSE oder Verbesserungen der 8-sprachigen Dokumentation.

Führe vor einem Pull Request bitte die lokalen Prüfungen aus:

```sh
cargo fmt --check && cargo test --locked
```

- Teile dein Setup oder diskutiere Ideen in den [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions).
- Melde Fehler oder Funktionswünsche über [GitHub Issues](https://github.com/wnzai/magpie-rust/issues).
- Details zum Ablauf findest du in [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Verwandte Projekte & Dank an Upstream

> **Dank an Upstream:** Großer Dank an [@yetone](https://github.com/yetone) und das 51K-Sterne-Projekt **[yetone/magpie](https://github.com/yetone/magpie)** für die Pionierarbeit beim einheitlichen Agent-Pool. Magpie-Rust ist eine unabhängige reine Rust-Neufassung mit 17× kleinerem Binary (`6.7 MiB`), `5xx`-Schutz vor Doppelabrechnung, Task-Anti-Loop-Budgets und Handy-Not-Aus.

Weitere Open-Source-Projekte von [@wnzai](https://github.com/wnzai):

- **[UnRattle](https://github.com/wnzai/unrattle)** ([unrattle.online](https://unrattle.online/)) — Übersetzt Anthropic Rattle (`.rt`) in Millisekunden in idiomatische Rust-Cargo-Projekte (Browser-WASM + Offline-CLI).
- **[Curtain](https://github.com/wnzai/curtain)** — Zeigt und maskiert, was Computer-Use-Agenten auf deinem Mac-Bildschirm sehen.
- **[Parachute](https://github.com/wnzai/parachute)** — Schwärzt vertrauliche Texte und Screenshots lokal vor dem Versand an die KI und erkennt versteckte Prompt-Injections.
- **[PortaPlug](https://github.com/wnzai/portaplug)** — Konvertiert und startet OpenAI/Codex-Plugins nahtlos in Claude Code, Cursor und OpenCode.

Community · [LINUX DO](https://linux.do/)

[Weitere Tools ↗](https://github.com/wnzai) · [PixelPatch](https://github.com/wnzai/pixelpatch) · [Kerf3D](https://github.com/wnzai/kerf3d)

## ⭐ Star History

<a href="https://www.star-history.com/?repos=wnzai%2Fmagpie-rust&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&theme=dark&legend=top-left" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&legend=top-left" />
    <img alt="Star History Chart for wnzai/magpie-rust" src="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&legend=top-left" />
  </picture>
</a>

---

<div align="center">

### **Hilfreich? Dann lass gerne einen ⭐ Star da!**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>MIT-Lizenz · Reines Rust · Keine Telemetrie · Unabhängiges Projekt (nicht mit yetone/magpie verbunden) · <a href="https://github.com/wnzai">@wnzai</a></sub>

</div>

## Lizenz

[MIT](LICENSE)
