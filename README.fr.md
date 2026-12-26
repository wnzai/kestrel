<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · **Français**

<a href="https://wnzai.github.io/magpie-rust/?lang=fr">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**La ceinture de sécurité de 6.7 MiB pour agents à clés API.**

<a href="https://wnzai.github.io/magpie-rust/?lang=fr">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — La ceinture de sécurité de 6.7 MiB pour agents à clés API : 17× plus léger, 4.6 MiB RAM, +61 µs p50, bascule 429 et arrêt mobile" />
</picture>
</a>

### **2 h du matin : Claude Code bloque sur un `429` — ou un agent en boucle brûle votre facture d’API toute la nuit.**

**Magpie-Rust est la ceinture de sécurité de `6.7 MiB` en Rust pur pour agents à clés API** (**17× plus léger**, `4.6 MiB` RAM au repos, `+61 µs` p50). Lancez `magpie-rust setup` pour connecter Claude Code, Codex, OpenCode ou Gemini CLI avec routage `429` et `usage`, anonymisation en mémoire, suivi des coûts, zéro double facturation `5xx` et arrêt mobile.

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.4) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.3.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 Site web](https://wnzai.github.io/magpie-rust/?lang=fr)** · **[🕹️ Démo interactive](https://wnzai.github.io/magpie-rust/?lang=fr#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-android-v0.12.4-vc38-release.apk)** · **[⭐ Star](https://github.com/wnzai/magpie-rust)**

**[Essai sans installation](https://wnzai.github.io/magpie-rust/#live-demo) · [Premier lancement et alertes](docs/first-run.md)**

```sh
brew install wnzai/tap/magpie-rust
# ou : curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.4/scripts/install.sh | sh -s -- v0.12.4
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=fr#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Scène interactive Magpie-Rust (simulée) : agents liés à provider/model, basculement de groupe sur 429, changement de profil, barres de quota, blocage des boucles et bouton PAUSE du téléphone." />
</picture>
</a>

<sub>Démo simulée de la scène du site (aucune connexion locale, aucun appel payant) — <a href="https://wnzai.github.io/magpie-rust/?lang=fr#live-demo">essayez-la dans votre navigateur ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="Agents → magpie-rust sur 127.0.0.1:8787 → pool de fournisseurs avec basculement de groupe sur 429, pont OpenAI ↔ Anthropic et coupe-circuit mobile." width="960" />
</picture>

</div>

### Pourquoi choisir Magpie-Rust

| Critère | 🦀 **Magpie-Rust (`v0.12.3`)** | 🐦 **[Magpie](https://github.com/yetone/magpie) (`v0.1.7254`)** | 😵 **Clés directes** |
| :--- | :--- | :--- | :--- |
| **Connexion par abonnement (ChatGPT Pro / Claude Max)** | `auth import` + Passthrough d’abonnement (le même agent garde son abonnement + ceinture + bascule `429` vers clé API) | ✅ Partage d’abonnement inter-agents | ❌ |
| **Binaire CLI (macOS arm64)** | **`6.7 MiB`** Rust pur (**17× plus léger**) | `111.1 MiB` binaire Go | — |
| **Installeur macOS** | **`6.1 MiB`** DMG Tauri 2 (**7,4× plus léger**) | `44.5 MiB` DMG | — |
| **RAM au repos / charge** | **`4.6 MiB`** repos · **`5.6 MiB`** charge | Runtime Go + GUI | — |
| **Surcoût p50** | **`+61 µs`** JSON · **`+91 µs`** SSE (Apple M5) | Saut proxy Go | `0 µs` |
| **Commandes CLI style Magpie** | ✅ `claude`/`codex`/`opencode`/`gemini`, `group`, `save`/`use`, `quota` | ✅ Natif | ❌ Édition manuelle |
| **Claude Code & Codex 0.179.0** | ✅ Vérifié dans [`tests/clients.rs`](tests/clients.rs) | ✅ Natif | API native seule |
| **Bascule `429` & pont** | ✅ Saut auto + pont OpenAI ↔ Anthropic fail-closed | ✅ Intégré | ❌ Bloque sur `429` |
| **Anti-double-facturation `5xx`** | ✅ Sûr par défaut (`Idempotency-Key` / `--failover-on-5xx`) | Rejeu standard | ❌ Selon le client |
| **Budgets anti-boucle** | ✅ `HTTP 400` local + blocage des doublons (`X-Magpie-Task-Id`) | ❌ Absent | ❌ Facture hors contrôle |
| **Coupe-circuit mobile** | ✅ PWA HTTPS LAN + APK signé `~80 KiB` → `HTTP 503` | ❌ Absent | ❌ Pas d’arrêt distant |
| **Restauration exacte** | ✅ `.magpie-rust.bak` sans perte (lit aussi `.magpie-rust.bak`) | Réécriture | ❌ Sauvegarde manuelle |
| **Anonymisation de confidentialité** | ✅ `magpie-rust privacy on` (jetons stables, JSON/SSE/pont, RAM uniquement) | ✅ Intégré | ❌ Secrets en clair |
| **Suivi des coûts** | ✅ Grille tarifaire intégrée + `price set`, colonne USD dans `quota` | ✅ Intégré | ❌ Vérifier les factures |
| **Routage `usage`** | ✅ `failover` / `round-robin` / `usage` (moins utilisé d’abord) | ✅ Intégré | ❌ Bascule manuelle |
| **Partage LAN + quotas par appelant** | ✅ `magpie-rust share on` + `key add` (hachage SHA-256, limites jour/mois → `429`, `/api/status` protégé) | ✅ Intégré | ❌ Partager les vraies clés |
| **Routage `pace`** | ✅ `routing=pace` (`quota_restant / temps_avant_reset` via `--quota-limit` & `--quota-reset`) | ✅ Intégré | ❌ Bascule manuelle |
| **Pour qui (Who it's for)** | Utilisateurs de clés API, forfaits coding (GLM / Kimi / DeepSeek) et modèles locaux cherchant une ceinture contre les `429` et boucles | Utilisateurs mutualisant des abonnements ChatGPT Pro / Claude Max / Copilot | Clé unique, usage manuel léger |

<sub>**Sources reproductibles :** tailles issues de `gh release view v0.12.3` et `gh api repos/yetone/magpie/releases/latest` (`v0.1.7254`) ; latence et RSS mesurés sur Apple M5 en mock local `v0.5.0` (`cargo run --release --locked --example overhead -- target/release/magpie-rust`).</sub>

> **Périmètre & passthrough :** Conçu pour les clés API, forfaits coding par clé (GLM, Kimi, DeepSeek, etc.) et modèles locaux — plus le **passthrough d’abonnement pour un même agent** (`magpie-rust claude passthrough`) avec budgets anti-boucle, coupe-circuit mobile et bascule `429` optionnelle.
>
> Importez les identifiants OAuth d’une CLI connectée avec `magpie-rust auth import codex` (ou `claude`, `gemini`). Les jetons sont stockés dans `~/.config/magpie-rust/magpie.json` (mode Unix 0600). Vérifiez l’état avec `magpie-rust auth status` et choisissez un modèle disponible pour votre compte, par exemple `magpie-rust codex codex-oauth/gpt-5.6-luna`.

### Installation en une ligne

```sh
brew install wnzai/tap/magpie-rust
# ou : curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
# ajoutez vos comptes (clés uniquement en variables d’environnement)
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# un groupe de basculement entre forfaits
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# liez les agents, enregistrez la scène
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# démarrez, vérifiez, lisez le registre d’usage
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

macOS arm64 / Linux x86_64. Le script vérifie le `.sha256` puis installe `magpie-rust` (et l’alias compatible `magpie-rust`) dans `~/.local/bin`. Windows : téléchargez le `.zip` depuis les Releases.

### 🤖 Ou laissez votre agent s’en charger

> Installe magpie-rust depuis github.com/wnzai/magpie-rust (via `brew install wnzai/tap/magpie-rust` ou le script vérifié), ajoute mes fournisseurs avec `magpie-rust provider add`, crée un groupe de basculement, attribue mon agent avec `magpie-rust claude group/<name>`, lance `magpie-rust up` et `magpie-rust doctor`, puis affiche `magpie-rust quota` sans requête payante.

### Téléchargements (v0.12.4)

| macOS | Windows | Linux | Coupe-circuit Android |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-android-v0.12.4-vc38-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/SHA256SUMS.txt) |

> [!TIP]
> **Installation macOS sans quarantaine (double-clic direct) :** `curl` n’ajoute pas `com.apple.quarantine` :
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.4/scripts/install.sh | sh -s -- --desktop v0.12.4
> ```
> Si vous avez téléchargé le `.dmg` dans un navigateur (signature ad-hoc, non notarisé par Apple) : sur **macOS 15+**, ouvrez-le une fois puis autorisez-le dans **Réglages Système → Confidentialité et sécurité → Ouvrir quand même** (macOS 11–14 : clic droit → Ouvrir).

> [!NOTE]
> **En toute transparence :** la scène du site, les GIF et les captures utilisent des données simulées ou fictives et ne touchent jamais votre machine. Les variables `MAGPIE_RUST_*`, `X-Magpie-Task-Id`, `.magpie-rust.bak` et l’alias `magpie-rust` restent pris en charge.

## Pourquoi un périmètre plus restreint que [Magpie](https://github.com/yetone/magpie) ?

Magpie-Rust transmet les noms de modèles et /v1/models tels quels. Aucun catalogue à synchroniser, marché d’extensions, MCP Hub ou classement automatique. Une API suffit, avec séparation par protocole si nécessaire.

L’application et la CLI partagent la même configuration. Fermez les clients. La connexion crée une sauvegarde .magpie-rust.bak et un marqueur .magpie-rust.json par fichier. La déconnexion restaure l’original exact ou supprime le nouveau fichier. Fusionnez manuellement les modifications ultérieures. doctor vérifie le port, la latence TCP et les clients. Utilisez --home DIR pour isoler le test.

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | Variable d’environnement | API |
| --- | --- | --- |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | Clé indépendante réservée à Anthropic (CLI/env uniquement, jamais dans `magpie-rust.env`) |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | Clé indépendante réservée à OpenAI (CLI/env uniquement, jamais dans `magpie-rust.env`) |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | Autorise le basculement POST avec un `Idempotency-Key` non vide |

Basculement dans l’ordre uniquement en cas d’échec de connexion, délai dépassé, HTTP 429/5xx ou quota explicitement épuisé (402/422). Jamais après le début du flux ni sur un HTTP 200 vide. Le premier serveur peut avoir traité la requête malgré le délai dépassé. **Utilisez uniquement des cibles de confiance. Chaque serveur sollicité reçoit le corps initial et Authorization ou x-api-key. Aucune télémétrie.** Après envoi du POST, le basculement exige --shared-idempotency et une déduplication commune par Idempotency-Key entre serveurs de confiance.

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [Notes de version v0.12.4](docs/releases/v0.12.4.md) (passerelles bidirectionnelles Chat ↔ Messages et Responses sans état, contrôle SSE, bascule 503 sécurisée et APK Android signé)


- **Quotas** — Limite la taille du corps par requête et le cumul des octets et des requêtes par X-Magpie-Task-Id. La réponse HTTP 400 indique dans error.message l’option à modifier et fournit reason, estimate et limit.
- **Blocage des doublons** — Au-delà du seuil dans la fenêtre prévue, les requêtes de méthode, chemin, paramètres, identifiants, tâche et corps identiques sont bloquées avant transmission (duplicate_request).
- **JSON / SSE** — L’ordre des octets JSON et SSE est préservé. Une fin tool_calls sans fragment d’appel d’outil ou une déconnexion du serveur interrompt le flux avec une erreur. Un flux commencé n’est jamais relancé.

> Les quotas portent sur le nombre de requêtes et les octets du corps. Octets de sortie et jetons déclarés servent aux statistiques. Les estimations ne chiffrent ni facture ni économies. La mémoire est vidée au redémarrage. Maximum de 4096 tâches et 4096 empreintes actives. Aucune authentification intégrée ni répartition de charge.



<a id="start"></a>

## Démarrage rapide

### 1. Installation

Linux x86_64 · macOS arm64 — Le script vérifie la dernière version avec .sha256 et l’installe dans ~/.local/bin.

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
magpie-rust --version
```

Si nécessaire, ajoutez `~/.local/bin` avec la commande `export PATH=...` affichée. Pour fixer la version, utilisez `... | sh -s -- v0.12.4`

Windows x86_64 — Téléchargez le ZIP et le fichier .sha256 puis vérifiez avec Get-FileHash. [Déploiement](docs/deployment.md#install-a-github-release)

Compiler avec Rust stable et Cargo — `cargo install --locked --git https://github.com/wnzai/magpie-rust`

### 2. Configurer et démarrer

```sh
magpie-rust init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
magpie-rust serve
```

`magpie-rust init` écrit `~/.config/magpie-rust/magpie-rust.env`, le profil Codex et la configuration OpenCode dans le même dossier, puis indique la suite. Omettez `/v1` dans l’URL de base, les clients envoient déjà `/v1/...`. `magpie-rust serve` écrit une ligne JSON par requête sur stderr.

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz renvoie 200 ok si la passerelle fonctionne, sans vérifier le serveur cible ni les identifiants.

Magpie-Rust transmet les noms de modèles et /v1/models tels quels. Aucun catalogue à synchroniser, marché d’extensions, MCP Hub ou classement automatique. Une API suffit, avec séparation par protocole si nécessaire.



### 3. Connecter les clients

Utilisez uniquement des cibles de confiance. Chaque serveur sollicité reçoit le corps initial et Authorization ou x-api-key. Aucune télémétrie.

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

Copiez le profil généré dans le dossier de configuration de Codex.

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

Vous pouvez aussi intégrer `provider.magpie-rust` au fichier `opencode.json` du projet.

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

Choisissez un modèle disponible sur la cible pour Codex et OpenCode avec `magpie-rust init --model <name>`. Un échange en flux avec appel d’outil a été vérifié pour chaque client sur un serveur simulé local.

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### Quotas par tâche

`X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` — L’ID et les identifiants isolent chaque tâche. Sans ID, la limite individuelle et le blocage des doublons restent actifs. Envoyez l’en-tête une seule fois.

| CLI | X-Magpie-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

### Docker

Compose publie uniquement sur la boucle locale de l’hôte (127.0.0.1:8787). Choisissez une cible accessible depuis le conteneur. Ajoutez une authentification et TLS avant toute exposition externe.

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
MAGPIE_RUST_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[Déploiement](docs/deployment.md) · [Plateformes prises en charge](docs/support-matrix.md) · [Architecture](docs/architecture.md)

<a id="desktop"></a>

## Magpie-Rust Desktop

[`app/`](app/) — L’application Tauri 2 démarre et arrête le même binaire magpie-rust et écrit la configuration comme magpie-rust init. Copiez les commandes de connexion et ajustez les quotas et la fenêtre de détection. Chaque seconde, le tableau de bord interroge GET /api/status pour afficher les quotas, la connectivité, la latence p50/p99 et les dernières requêtes. Les refus apparaissent en rouge avec leur motif. Le thème suit le système et le bandeau propose huit langues.

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Magpie-Rust Desktop v0.12.3, vraie interface rendue avec des données d’état simulées (aucun appel payant) : câblage réversible des clients, historique de bascule, quotas par tâche et requêtes bloquées en local." width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="Coupe-circuit mobile : suspendez les nouvelles requêtes depuis votre téléphone (mock.local)" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust Desktop v0.12.3, vraie interface rendue avec des données d’état simulées (aucun appel payant) : câblage réversible des clients, historique de bascule, quotas par tâche et requêtes bloquées en local.</sub>

[Magpie-Rust Desktop v0.12.4](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.4) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

Les programmes d’installation ne sont pas signés. macOS Gatekeeper et Windows SmartScreen peuvent afficher un avertissement.

### Compilation locale

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — Ces commandes testent l’interface sans fenêtre, avec Chrome en mode sans interface et des données simulées pour les captures. Dans `app/src-tauri`, `cargo test` vérifie l’initialisation, le démarrage, l’état et l’arrêt du vrai binaire.

### `GET /api/status`

Le client et `Host` doivent être sur la boucle locale, sinon le serveur renvoie `403` contre le rebinding DNS. Aucune clé, aucun corps, paramètre de requête ou texte du modèle. Test TCP toutes les 10 s, latence des seules requêtes transmises et historique des 200 dernières.

- `version`, `uptime_s`, `config` (`listen`, `upstream`, Quotas)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`
- `providers`, `groups`, `profiles`, `active_profile`, `agent_routes`, `gate`, `usage_ledger` → pool de fournisseurs, groupes de basculement, profils, routes par agent, état du coupe-circuit et registre d’usage (jamais de clés API)

<a id="help"></a>

## Dépannage

Les clients interprètent 429 comme une limitation de débit et réessaient ou masquent le motif. Magpie-Rust répond donc par 400 en cas de refus. `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | Cause et solution |
| --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | Configuration absente. `magpie-rust init --upstream <URL>` · `MAGPIE_RUST_UPSTREAM` |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | Port occupé. Arrêtez l’autre processus ou modifiez le port et l’URL du client. `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | Retirez le suffixe `/v1`. `--upstream` |
| `upstream_unreachable` · stderr → `502 Magpie-Rust: could not connect to the upstream ...` | Démarrez le serveur ou corrigez son URL. Pour réessayer `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | Résumez la conversation ou augmentez la limite (premier échange Claude Code ≈ 90 KB). `--max-request-bytes` ≤ 64 MiB |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | Quota épuisé. Utilisez un nouvel ID ou augmentez les limites. `X-Magpie-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | Quatre envois identiques en 2 s. Vérifiez la boucle de tentatives, augmentez le seuil ou désactivez la détection. `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | Corrigez la valeur et ne répétez pas l’en-tête. `X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## Performances

Apple M5 avec réponse locale simulée immédiate, hors temps de traitement du modèle. Le schéma est illustratif. Médiane de trois exécutions en mode release, en direct ou via Magpie-Rust vers le simulateur dans le même processus. Un bloc par événement SSE.

Apple M5 (10 cœurs) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.12.3 ↗](docs/releases/v0.12.3.md#local-verification)

| API | p50 Direct | p50 Magpie-Rust | p99 Direct | p99 Magpie-Rust | Débit (Direct) | Débit (Magpie-Rust) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Avec les réglages par défaut, 200 requêtes de chauffe puis 2000 en série. Débit sur 32 connexions simultanées pendant 5 s sans détection des doublons, car le seuil est de 4096 corps distincts en 2 s (environ 2000/s). `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.6 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## Paramètres

Priorité décroissante — CLI → `MAGPIE_RUST_*` → `$MAGPIE_RUST_CONFIG` (`~/.config/magpie-rust/magpie-rust.env`, `KEY=VALUE`) · `magpie-rust serve --help`

| Option | Variable d’environnement | Valeur par défaut |
| --- | --- | --- |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | obligatoire |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000 (0 pour désactiver) |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |

## Confidentialité et limites

- Les journaux JSON sur stderr (request, response_usage) excluent paramètres de requête, corps, invites, texte du modèle, identifiants d’accès et ID de tâche bruts.
- Basculement dans l’ordre uniquement en cas d’échec de connexion, délai dépassé, HTTP 429/5xx ou quota explicitement épuisé (402/422). Jamais après le début du flux ni sur un HTTP 200 vide. Le premier serveur peut avoir traité la requête malgré le délai dépassé. Après envoi du POST, le basculement exige --shared-idempotency et une déduplication commune par Idempotency-Key entre serveurs de confiance.
- L’analyse de l’usage lit au plus 1 MiB de JSON non compressé. Chaque événement SSE est limité à 1 MiB. Un flux compressé entraîne unsupported_sse_encoding.
- HTTP → `x-magpie-estimate-bytes`, `x-magpie-limit-bytes` · `X-Magpie-Task-Id` → `x-magpie-task-requests`, `x-magpie-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## Tests

```sh
cargo test --offline --locked
```

Après installation des dépendances, les tests locaux rejouent de vraies requêtes clientes sans modèle ni accès Internet. [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## Site statique et régénération des ressources

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

Aucune police externe, aucun script tiers ni traceur.

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

- `python3 scripts/brand/hero.py`
- `python3 assets/brand/src/build.py` ([assets/brand](assets/brand/README.md))
- `python3 -I scripts/brand/demo.py target/release/magpie-rust assets/demo.svg`

## Foire aux questions (FAQ)

<details>
<summary><strong><code>magpie-rust connect</code> risque-t-il de casser ou d’écraser ma configuration Claude Code, Codex ou OpenCode ? Comment revenir en arrière ?</strong></summary>

Non. Avant toute modification, `magpie-rust connect` crée une sauvegarde sans perte `.magpie-rust.bak` ainsi qu’un marqueur `.magpie-rust.json` (fermez d’abord les clients). La commande `magpie-rust disconnect all` restaure les octets d’origine à l’identique ou supprime les fichiers nouvellement créés. Si vous avez modifié le fichier manuellement après la connexion, Magpie-Rust vous avertit au lieu d’écraser vos changements.

</details>

<details>
<summary><strong>Le pont OpenAI ↔ Anthropic ou la bascule 503 peuvent-ils mélanger ou exposer mes clés API ?</strong></summary>

Jamais. Les routes de même protocole transmettent votre en-tête `Authorization` ou `x-api-key` d’origine uniquement au serveur correspondant. Les ponts inter-protocoles (`/bridge/v1/*`) et la bascule `503` ne transmettent **jamais** les identifiants d’un fournisseur à un autre : ils exigent des clés indépendantes via `--anthropic-api-key` (`MAGPIE_RUST_ANTHROPIC_API_KEY`) ou `--openai-api-key` (`MAGPIE_RUST_OPENAI_API_KEY`) en ligne de commande ou variable d’environnement uniquement. Aucune clé n’est écrite dans `magpie-rust.env`, `/api/status` ni dans les journaux stderr.

</details>

<details>
<summary><strong>Le coupe-circuit mobile nécessite-t-il un serveur cloud ou un compte ?</strong></summary>

Non, il fonctionne exclusivement sur votre réseau local (LAN) en HTTPS (`companion.py` sur `:9443`), avec un certificat approuvé par votre téléphone et un QR code ou lien à usage unique (session `HttpOnly` de 24 h, aucune clé de fournisseur sur le téléphone). La passerelle reste liée à `127.0.0.1:8787`, et le compagnon est en lecture seule par défaut sauf si `--control-dir` est explicitement activé.

</details>

<details>
<summary><strong>Pourquoi garder un périmètre plus restreint que Magpie ?</strong></summary>

Magpie-Rust se concentre sur une couche de sécurité locale en Rust pur de `6.7 MiB` (`4.6 MiB` de RAM au repos, `+61 µs` JSON p50) qui transmet tels quels les ID de modèle et `/v1/models`. Il omet volontairement catalogue susceptible de dériver, marché d’extensions, MCP Hub et classifieur automatique afin de minimiser la maintenance et les points de défaillance.

</details>

<details>
<summary><strong>Pourquoi les blocages locaux renvoient-ils HTTP 400 plutôt que 429 ?</strong></summary>

Claude Code, Codex et OpenCode interprètent `429` comme une limitation temporaire du fournisseur et réessaient en boucle ou masquent le motif. Renvoyer `400` avec `x-should-retry: false` arrête immédiatement la boucle et indique le paramètre exact à ajuster. Le nom du binaire (`magpie-rust`), le dossier `~/.config/magpie-rust/` et le suffixe `.magpie-rust.bak` sont unifiés avec migration automatique au premier lancement.

</details>

## Documentation

| Document | Contenu |
| --- | --- |
| [Notes de version (`v0.12.4`)](docs/releases/v0.12.4.md) | Liens symboliques, mises à jour atomiques de la configuration et réinitialisation du journal |
| [Journal des changements (`CHANGELOG`)](CHANGELOG.md) | Historique complet version par version |
| [Architecture](docs/architecture.md) | Flux des requêtes, garde-fous, limites des ponts et porte de pause |
| [Guide de déploiement](docs/deployment.md) | Binaires précompilés, Docker Compose, contrôles de santé et isolation |
| [Matrice de support](docs/support-matrix.md) | Plateformes vérifiées, versions de clients et couverture fonctionnelle |
| [Signature Android](mobile/android/SIGNING.md) | Signature APK hors ligne, empreinte de certificat épinglé et vérification des sommes de contrôle |
| [Politique de sécurité](SECURITY.md) | Modèle de menace, isolation des identifiants et signalement de vulnérabilités |
| [Guide de contribution](CONTRIBUTING.md) | Flux de développement, conventions et liste de contrôle PR |

## Contribution et communauté

Les contributions sont les bienvenues : nouveaux adaptateurs de câblage pour d’autres clients de codage IA, tests de cas limites pour la traduction inter-protocoles et SSE, ou amélioration de la documentation dans les 8 langues.

Avant d’ouvrir une pull request, lancez les vérifications locales :

```sh
cargo fmt --check && cargo test --locked
```

- Partagez votre configuration ou lancez un échange dans [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions).
- Signalez un bug ou proposez une fonctionnalité via [GitHub Issues](https://github.com/wnzai/magpie-rust/issues).
- Consultez [`CONTRIBUTING.md`](CONTRIBUTING.md) pour les consignes détaillées.

## Projets associés et remerciements

> **Remerciements :** Un grand merci à [@yetone](https://github.com/yetone) et au projet **[yetone/magpie](https://github.com/yetone/magpie)** (51K★) pour avoir popularisé le pool unifié multi-forfaits. Magpie-Rust est une réécriture indépendante en Rust pur : binaire 17× plus léger (`6.7 MiB`), protection anti-double-facturation `5xx`, budgets anti-boucle et arrêt d’urgence sur mobile.

Autres projets open source de [@wnzai](https://github.com/wnzai) :

- **[UnRattle](https://github.com/wnzai/unrattle)** ([unrattle.online](https://unrattle.online/)) — Convertit Anthropic Rattle (`.rt`) en projets Rust Cargo idiomatiques en quelques millisecondes (WASM navigateur + CLI hors ligne).
- **[Curtain](https://github.com/wnzai/curtain)** — Visualisez et masquez ce que les agents de contrôle voient sur votre écran Mac.
- **[Parachute](https://github.com/wnzai/parachute)** — Masque automatiquement en local les textes et captures sensibles avant l’envoi à l’IA et détecte les injections cachées.
- **[PortaPlug](https://github.com/wnzai/portaplug)** — Convertit et exécute les plugins OpenAI/Codex dans Claude Code, Cursor et OpenCode.

Communauté · [LINUX DO](https://linux.do/)

[Autres outils ↗](https://github.com/wnzai) · [PixelPatch](https://github.com/wnzai/pixelpatch) · [Kerf3D](https://github.com/wnzai/kerf3d)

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

### **Ce projet vous est utile ? Offrez-lui une ⭐ Star sur GitHub !**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>Licence MIT · Rust pur · Zéro télémétrie · Projet indépendant (non affilié à yetone/magpie) · <a href="https://github.com/wnzai">@wnzai</a></sub>

</div>

## Licence

[MIT](LICENSE)
