<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español** · [Deutsch](README.de.md) · [Français](README.fr.md)

<a href="https://wnzai.github.io/magpie-rust/?lang=es">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**Cinturón de seguridad de 6.7 MiB para agentes con claves API.**

<a href="https://wnzai.github.io/magpie-rust/?lang=es">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — Cinturón de seguridad de 6.7 MiB para agentes con claves API: 17× menor, 4.6 MiB RAM, +61 µs p50, failover 429 y corte móvil" />
</picture>
</a>

### **2 AM: Claude Code choca con un `429` y se congela — o un agente en bucle quema tu factura de API toda la noche.**

**Magpie-Rust es el cinturón de seguridad de `6.7 MiB` en Rust puro para agentes con claves API** (**17× menor**, `4.6 MiB` RAM en reposo, `+61 µs` p50). Ejecuta `magpie-rust setup` para conectar Claude Code, Codex, OpenCode o Gemini CLI con enrutamiento `429` y `usage`, anonimización en memoria, seguimiento de costos, cero doble cobro `5xx` y corte móvil.

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.4) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.3.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 Sitio web](https://wnzai.github.io/magpie-rust/?lang=es)** · **[🕹️ Demo interactiva](https://wnzai.github.io/magpie-rust/?lang=es#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-android-v0.12.4-vc38-release.apk)** · **[⭐ Star](https://github.com/wnzai/magpie-rust)**

**[Probar sin instalar](https://wnzai.github.io/magpie-rust/#live-demo) · [Primer inicio y avisos](docs/first-run.md)**

```sh
brew install wnzai/tap/magpie-rust
# o: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.4/scripts/install.sh | sh -s -- v0.12.4
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=es#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Escenario interactivo de Magpie-Rust (simulado): agentes vinculados a provider/model, failover de grupo en 429, cambio de perfil, barras de cuota, bloqueo de bucles y botón PAUSE del móvil." />
</picture>
</a>

<sub>Demo simulada del escenario web (sin conexión local ni llamadas de pago) — <a href="https://wnzai.github.io/magpie-rust/?lang=es#live-demo">pruébala en tu navegador ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="Agentes → magpie-rust en 127.0.0.1:8787 → pool de proveedores con failover en 429, puente OpenAI ↔ Anthropic y parada móvil." width="960" />
</picture>

</div>

### Por qué elegir Magpie-Rust

| Dimensión | 🦀 **Magpie-Rust (`v0.12.3`)** | 🐦 **[Magpie](https://github.com/yetone/magpie) (`v0.1.7254`)** | 😵 **Claves directas** |
| :--- | :--- | :--- | :--- |
| **Inicio de sesión por suscripción (ChatGPT Pro / Claude Max)** | `auth import` + Passthrough de suscripción (el mismo agente mantiene su propia suscripción + cinturón + fallback `429` a API key) | ✅ Compartir suscripción entre agentes | ❌ |
| **Binario CLI (macOS arm64)** | **`6.7 MiB`** Rust puro (**17× menor**) | `111.1 MiB` binario Go | — |
| **Instalador macOS** | **`6.1 MiB`** DMG Tauri 2 (**7.4× menor**) | `44.5 MiB` DMG | — |
| **RAM en reposo / carga** | **`4.6 MiB`** reposo · **`5.6 MiB`** carga | Runtime Go + GUI | — |
| **Latencia p50 añadida** | **`+61 µs`** JSON · **`+91 µs`** SSE (Apple M5) | Salto proxy Go | `0 µs` |
| **Comandos CLI estilo Magpie** | ✅ `claude`/`codex`/`opencode`/`gemini`, `group`, `save`/`use`, `quota` | ✅ Nativo | ❌ Edición manual |
| **Claude Code & Codex 0.179.0** | ✅ Verificado en [`tests/clients.rs`](tests/clients.rs) | ✅ Nativo | Solo API nativa |
| **Failover `429` y puente** | ✅ Salto automático + puente OpenAI ↔ Anthropic fail-closed | ✅ Integrado | ❌ Se detiene en `429` |
| **Anti-doble-cobro `5xx`** | ✅ Seguro por defecto (`Idempotency-Key` / `--failover-on-5xx`) | Reintento estándar | ❌ Depende del cliente |
| **Presupuestos anti-bucle** | ✅ `HTTP 400` local + bloqueo de duplicados (`X-Magpie-Task-Id`) | ❌ No incluido | ❌ Factura descontrolada |
| **Corte móvil en un toque** | ✅ PWA HTTPS LAN + APK firmado `~80 KiB` → `HTTP 503` | ❌ No incluido | ❌ Sin corte remoto |
| **Restauración byte a byte** | ✅ `.magpie-rust.bak` sin pérdidas (lee copias `.magpie-rust.bak`) | Reescritura | ❌ Copias manuales |
| **Anonimización de privacidad** | ✅ `magpie-rust privacy on` (marcadores estables, JSON/SSE/inter-protocolo, solo en RAM) | ✅ Integrado | ❌ Secretos sin ocultar |
| **Seguimiento de costos** | ✅ Tabla de precios integrada + `price set`, columna USD en `quota` | ✅ Integrado | ❌ Revisar paneles |
| **Enrutamiento `usage`** | ✅ `failover` / `round-robin` / `usage` (menos usado primero) | ✅ Integrado | ❌ Cambio manual |
| **Compartición LAN + cuotas por llamador** | ✅ `magpie-rust share on` + `key add` (hashes SHA-256, límites diarios/mensuales → `429`, `/api/status` protegido) | ✅ Integrado | ❌ Compartir claves reales |
| **Enrutamiento `pace`** | ✅ `routing=pace` (`cuota_restante / tiempo_hasta_reinicio` con `--quota-limit` y `--quota-reset`) | ✅ Integrado | ❌ Cambio manual |
| **Para quién es (Who it's for)** | Usuarios de claves API, planes coding (GLM / Kimi / DeepSeek) y modelos locales que quieren un cinturón contra `429` y facturas descontroladas | Usuarios que agrupan suscripciones iniciadas de ChatGPT Pro / Claude Max / Copilot | Clave única, uso manual ocasional |

<sub>**Fuentes reproducibles:** tamaños de `gh release view v0.12.3` y `gh api repos/yetone/magpie/releases/latest` (`v0.1.7254`); latencia y RSS del baseline mock `v0.5.0` en Apple M5 (`cargo run --release --locked --example overhead -- target/release/magpie-rust`).</sub>

> **Alcance y passthrough:** Pensado para claves API, planes coding por clave (GLM, Kimi, DeepSeek, etc.) y modelos locales — más **passthrough de suscripción en el mismo agente** (`magpie-rust claude passthrough`) con presupuestos anti-bucle, corte móvil y fallback `429` opcional.
>
> Importa credenciales OAuth de una CLI con sesión iniciada con `magpie-rust auth import codex` (también `claude` o `gemini`). Los tokens se guardan en `~/.config/magpie-rust/magpie.json` (modo 0600 en Unix). Consulta `magpie-rust auth status` y elige un modelo disponible para tu cuenta, por ejemplo `magpie-rust codex codex-oauth/gpt-5.6-luna`.

### Instala en una línea

```sh
brew install wnzai/tap/magpie-rust
# o: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
# añade cuentas (las claves solo en variables de entorno)
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# un grupo de failover entre planes
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# asigna agentes y guarda el escenario
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# arranca, comprueba y lee el registro de uso
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

macOS arm64 / Linux x86_64. El script verifica el `.sha256` e instala `magpie-rust` (más el alias compatible `magpie-rust`) en `~/.local/bin`. Windows: descarga el `.zip` desde Releases.

### 🤖 O deja que tu agente lo haga

> Instala magpie-rust desde github.com/wnzai/magpie-rust (con `brew install wnzai/tap/magpie-rust` o el instalador verificado), añade mis proveedores con `magpie-rust provider add`, crea un grupo de failover, asigna mi agente con `magpie-rust claude group/<name>`, ejecuta `magpie-rust up` y `magpie-rust doctor` y muestra `magpie-rust quota` sin hacer ninguna petición de pago.

### Descargas (v0.12.4)

| macOS | Windows | Linux | Interruptor Android |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-android-v0.12.4-vc38-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.4/SHA256SUMS.txt) |

> [!TIP]
> **Instalación en macOS sin cuarentena (doble clic directo):** `curl` no añade `com.apple.quarantine`:
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.4/scripts/install.sh | sh -s -- --desktop v0.12.4
> ```
> Si descargaste el `.dmg` desde el navegador (firma ad-hoc, sin notarización de Apple): en **macOS 15+**, ábrelo una vez y autorízalo en **Ajustes del Sistema → Privacidad y seguridad → Abrir de todos modos** (en macOS 11–14: clic derecho → Abrir).

> [!NOTE]
> **Letra pequeña honesta:** el escenario del sitio, los GIF y las capturas usan datos simulados o de prueba y nunca tocan tu equipo. Las variables heredadas `MAGPIE_RUST_*`, `X-Magpie-Task-Id`, `.magpie-rust.bak` y el alias `magpie-rust` siguen siendo compatibles.

## Por qué un alcance menor que [Magpie](https://github.com/yetone/magpie)

Magpie-Rust transmite sin cambios los nombres de modelos y /v1/models. Prescinde de un catálogo que pueda quedar desfasado, mercado de complementos, MCP Hub y clasificación automática. Basta una API salvo que prefieras separar protocolos.

La aplicación y la CLI comparten la configuración. Cierra los clientes antes de conectar. Se crean una copia .magpie-rust.bak y una marca .magpie-rust.json por archivo. Al desconectar se restaura el original exacto o se elimina el archivo nuevo. Integra a mano los cambios posteriores. doctor comprueba el puerto, la latencia TCP y los clientes. Usa --home DIR para aislar la prueba.

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | Variable de entorno | API |
| --- | --- | --- |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | Clave independiente solo para Anthropic (CLI/entorno, nunca en `magpie-rust.env`) |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | Clave independiente solo para OpenAI (CLI/entorno, nunca en `magpie-rust.env`) |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | Permite conmutación de POST con `Idempotency-Key` no vacío |

Solo se cambia en orden por fallo de conexión, tiempo agotado, HTTP 429/5xx o cuota agotada explícita (402/422). Nunca tras iniciar el flujo ni con un HTTP 200 vacío. Un servidor puede haber procesado la solicitud aunque expire el plazo. **Usa solo destinos de confianza. Cada servidor al que se intenta conectar recibe el cuerpo original y Authorization o x-api-key. Sin telemetría.** Tras enviar un POST se requiere --shared-idempotency y deduplicación por Idempotency-Key entre destinos de confianza.

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [Notas de versión v0.12.4](docs/releases/v0.12.4.md) (puentes bidireccionales Chat ↔ Messages y Responses sin estado, verificación SSE, conmutación 503 segura y APK Android firmado)


- **Límites de uso** — Limita los bytes del cuerpo por solicitud y el total de bytes y solicitudes por X-Magpie-Task-Id. La respuesta HTTP 400 indica en error.message qué opción ajustar e incluye reason, estimate y limit.
- **Bloqueo de duplicados** — Si se supera el límite del intervalo, se bloquean antes del envío las solicitudes con el mismo método, ruta, consulta, credenciales, tarea y cuerpo (duplicate_request).
- **JSON / SSE** — JSON y SSE conservan el orden de los bytes. Si tool_calls termina sin datos incrementales de herramientas o se corta la conexión, el flujo termina con un error. No se reintenta un flujo iniciado.

> Los límites cuentan solicitudes y bytes del cuerpo. Los bytes de salida y los tokens declarados solo sirven para estadísticas. Las estimaciones no indican importes facturados ni ahorros. La memoria se borra al reiniciar. Máximo de 4096 tareas y 4096 resúmenes activos. Sin autenticación integrada ni balanceo.



<a id="start"></a>

## Inicio rápido

### 1. Instalar

Linux x86_64 · macOS arm64 — El instalador verifica la última versión con .sha256 y la instala en ~/.local/bin.

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
magpie-rust --version
```

Si hace falta, añade `~/.local/bin` con el `export PATH=...` indicado. Para fijar la versión usa `... | sh -s -- v0.12.4`

Windows x86_64 — Descarga el ZIP y .sha256 y verifica con Get-FileHash. [Despliegue](docs/deployment.md#install-a-github-release)

Compilar con Rust estable y Cargo — `cargo install --locked --git https://github.com/wnzai/magpie-rust`

### 2. Configurar e iniciar

```sh
magpie-rust init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
magpie-rust serve
```

`magpie-rust init` escribe `~/.config/magpie-rust/magpie-rust.env`, el perfil de Codex y la configuración de OpenCode en el mismo directorio e indica los pasos siguientes. Omite `/v1` en la URL base porque los clientes ya envían `/v1/...`. `magpie-rust serve` registra una línea JSON en stderr por solicitud.

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz devuelve 200 ok si la pasarela funciona. No comprueba el servidor de destino ni las credenciales.

Magpie-Rust transmite sin cambios los nombres de modelos y /v1/models. Prescinde de un catálogo que pueda quedar desfasado, mercado de complementos, MCP Hub y clasificación automática. Basta una API salvo que prefieras separar protocolos.



### 3. Conectar clientes

Usa solo destinos de confianza. Cada servidor al que se intenta conectar recibe el cuerpo original y Authorization o x-api-key. Sin telemetría.

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

Copia el perfil generado en el directorio de configuración de Codex.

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

También puedes integrar `provider.magpie-rust` en el archivo `opencode.json` del proyecto.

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

Con `magpie-rust init --model <name>` elige un modelo disponible en el destino para Codex y OpenCode. Se verificó un turno en streaming con llamada a herramienta por cliente contra un servidor simulado local.

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### Límites por tarea

`X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` — El ID y las credenciales aíslan cada tarea. Sin ID siguen vigentes el límite individual y el bloqueo de duplicados. Envía la cabecera una sola vez.

| CLI | X-Magpie-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

### Docker

Compose solo publica en la interfaz local del host (127.0.0.1:8787). Elige un destino accesible desde el contenedor. Añade autenticación y TLS antes de exponer la pasarela al exterior.

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
MAGPIE_RUST_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[Despliegue](docs/deployment.md) · [Plataformas compatibles](docs/support-matrix.md) · [Arquitectura](docs/architecture.md)

<a id="desktop"></a>

## Magpie-Rust Desktop

[`app/`](app/) — La aplicación Tauri 2 inicia y detiene el mismo binario magpie-rust, configura como magpie-rust init, permite copiar comandos y ajustar límites e intervalos de detección. Cada segundo, el panel consulta GET /api/status para mostrar cuotas, conectividad, latencia p50/p99 y solicitudes recientes. Las bloqueadas aparecen en rojo con el motivo. Sigue el tema del sistema y ofrece ocho idiomas en la barra superior.

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Magpie-Rust Desktop v0.12.3, interfaz real renderizada con datos de estado simulados (no es una ejecución de pago): conexión reversible de clientes, historial de conmutación, presupuestos por tarea y solicitudes bloqueadas en local." width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="Corte móvil: pausa nuevas solicitudes desde tu teléfono (mock.local)" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust Desktop v0.12.3, interfaz real renderizada con datos de estado simulados (no es una ejecución de pago): conexión reversible de clientes, historial de conmutación, presupuestos por tarea y solicitudes bloqueadas en local.</sub>

[Magpie-Rust Desktop v0.12.4](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.4) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

Los instaladores no están firmados. macOS Gatekeeper y Windows SmartScreen pueden mostrar advertencias.

### Compilación local

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — Prueban la interfaz sin abrir ventanas, con Chrome sin interfaz y datos simulados para las capturas. En `app/src-tauri`, `cargo test` comprueba inicialización, arranque, estado y parada del binario real.

### `GET /api/status`

Tanto el cliente como `Host` deben ser de bucle local. En caso contrario devuelve `403` para evitar la revinculación DNS. Excluye claves, cuerpos, consultas y texto del modelo. Sondeo TCP cada 10 s, latencia solo de solicitudes reenviadas e historial de las últimas 200.

- `version`, `uptime_s`, `config` (`listen`, `upstream`, Límites de uso)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`
- `providers`, `groups`, `profiles`, `active_profile`, `agent_routes`, `gate`, `usage_ledger` → pool de proveedores, grupos de failover, perfiles, rutas por agente, estado del interruptor y registro de uso (nunca claves de API)

<a id="help"></a>

## Solución de problemas

Se usa 400 porque los clientes interpretan 429 como limitación de frecuencia y reintentan u ocultan el motivo. `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | Causa y solución |
| --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | Falta la configuración. `magpie-rust init --upstream <URL>` · `MAGPIE_RUST_UPSTREAM` |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | Puerto ocupado. Detén el otro proceso o cambia el puerto y la URL del cliente. `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | Quita el sufijo `/v1`. `--upstream` |
| `upstream_unreachable` · stderr → `502 Magpie-Rust: could not connect to the upstream ...` | Inicia el servidor o corrige su URL. Para reintentar `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | Resume la conversación o eleva el límite (primer turno de Claude Code ≈ 90 KB). `--max-request-bytes` ≤ 64 MiB |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | Cuota agotada. Usa un ID nuevo o aumenta los límites. `X-Magpie-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | Cuatro envíos idénticos en 2 s. Revisa el bucle de reintentos, aumenta el límite o desactiva la detección. `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | Corrige el valor y evita repetir la cabecera. `X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## Rendimiento

Apple M5 con respuesta simulada local inmediata. Se excluye el tiempo del modelo. El diagrama es ilustrativo. Mediana de tres ejecuciones en modo release, con acceso directo o mediante Magpie-Rust al simulador en el mismo proceso. Un bloque por evento SSE.

Apple M5 (10 núcleos) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.12.3 ↗](docs/releases/v0.12.3.md#local-verification)

| API | p50 Directo | p50 Magpie-Rust | p99 Directo | p99 Magpie-Rust | Rendimiento (Directo) | Rendimiento (Magpie-Rust) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Con valores predeterminados, 200 solicitudes de calentamiento y 2000 secuenciales. Para el rendimiento, 32 conexiones simultáneas durante 5 s sin detección de duplicados porque el límite es de 4096 cuerpos distintos en 2 s (unos 2000/s). `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.6 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## Ajustes

Prioridad de mayor a menor — CLI → `MAGPIE_RUST_*` → `$MAGPIE_RUST_CONFIG` (`~/.config/magpie-rust/magpie-rust.env`, `KEY=VALUE`) · `magpie-rust serve --help`

| Opción | Variable de entorno | Valor predeterminado |
| --- | --- | --- |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | obligatoria |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000 (0 desactiva) |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |

## Privacidad y límites

- Los registros JSON de stderr (request, response_usage) omiten consultas, cuerpos, instrucciones, texto del modelo, credenciales e identificadores originales de tarea.
- Solo se cambia en orden por fallo de conexión, tiempo agotado, HTTP 429/5xx o cuota agotada explícita (402/422). Nunca tras iniciar el flujo ni con un HTTP 200 vacío. Un servidor puede haber procesado la solicitud aunque expire el plazo. Tras enviar un POST se requiere --shared-idempotency y deduplicación por Idempotency-Key entre destinos de confianza.
- Se analiza hasta 1 MiB de JSON sin comprimir para medir el uso. Cada evento SSE admite hasta 1 MiB. El SSE comprimido devuelve unsupported_sse_encoding.
- HTTP → `x-magpie-estimate-bytes`, `x-magpie-limit-bytes` · `X-Magpie-Task-Id` → `x-magpie-task-requests`, `x-magpie-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## Pruebas

```sh
cargo test --offline --locked
```

Una vez instaladas las dependencias, las pruebas locales reproducen solicitudes reales sin modelo ni conexión a internet. [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## Sitio estático y regeneración de recursos

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

Sin fuentes externas, scripts de terceros ni rastreadores.

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

- `python3 scripts/brand/hero.py`
- `python3 assets/brand/src/build.py` ([assets/brand](assets/brand/README.md))
- `python3 -I scripts/brand/demo.py target/release/magpie-rust assets/demo.svg`

## Preguntas frecuentes (FAQ)

<details>
<summary><strong>¿<code>magpie-rust connect</code> dañará o sobrescribirá mi configuración de Claude Code, Codex u OpenCode? ¿Cómo la restauro?</strong></summary>

No. Antes de modificar cualquier archivo, `magpie-rust connect` guarda una copia exacta `.magpie-rust.bak` junto con un marcador `.magpie-rust.json` (cierra primero los clientes). Ejecutar `magpie-rust disconnect all` restaura byte a byte los archivos originales o elimina los archivos nuevos. Si editaste el archivo manualmente después de conectar, Magpie-Rust te avisará en lugar de sobrescribir tus cambios.

</details>

<details>
<summary><strong>¿El puente OpenAI ↔ Anthropic o la conmutación 503 mezclan o filtran mis claves de API?</strong></summary>

Nunca. Las rutas del mismo protocolo reenvían tu `Authorization` o `x-api-key` original únicamente al upstream correspondiente. Los puentes entre protocolos (`/bridge/v1/*`) y la conmutación `503` **jamás** envían las credenciales de un proveedor a otro: exigen claves independientes mediante `--anthropic-api-key` (`MAGPIE_RUST_ANTHROPIC_API_KEY`) o `--openai-api-key` (`MAGPIE_RUST_OPENAI_API_KEY`) solo por CLI o entorno. Ninguna clave se escribe en `magpie-rust.env`, `/api/status` ni en los registros de stderr.

</details>

<details>
<summary><strong>¿El corte móvil necesita un servidor en la nube o una cuenta?</strong></summary>

No. Funciona únicamente en tu red LAN local mediante HTTPS (`companion.py` en `:9443`) con un certificado de confianza en el móvil y un código QR o enlace de un solo uso (sesión `HttpOnly` de 24 horas, sin claves de proveedores en el teléfono). La pasarela permanece en `127.0.0.1:8787` y el acompañante es de solo lectura salvo que actives explícitamente `--control-dir`.

</details>

<details>
<summary><strong>¿Por qué mantener un alcance más compacto que Magpie?</strong></summary>

Magpie-Rust se centra en ser una capa de seguridad local en Rust puro de `6.7 MiB` (`4.6 MiB` de RAM en reposo, `+61 µs` JSON p50) que transmite sin cambios los ID de modelo y `/v1/models`. Prescinde deliberadamente de catálogos que se desfasan, mercados de complementos, MCP Hub y clasificadores automáticos para reducir el mantenimiento y los puntos de fallo.

</details>

<details>
<summary><strong>¿Por qué los bloqueos locales devuelven HTTP 400 en lugar de 429?</strong></summary>

Claude Code, Codex y OpenCode interpretan `429` como una limitación temporal del upstream y reintentan u ocultan el motivo. Devolver `400` con `x-should-retry: false` detiene el bucle al instante e indica el parámetro exacto que puedes ajustar. El binario (`magpie-rust`), el directorio `~/.config/magpie-rust/` y el sufijo `.magpie-rust.bak` están unificados con migración automática en el primer arranque.

</details>

## Documentación

| Documento | Contenido |
| --- | --- |
| [Notas de la versión (`v0.12.4`)](docs/releases/v0.12.4.md) | Enlaces simbólicos, actualizaciones atómicas de la configuración y reinicio del registro de uso |
| [Registro de cambios (`CHANGELOG`)](CHANGELOG.md) | Historial completo versión por versión |
| [Arquitectura](docs/architecture.md) | Flujo de solicitudes, protecciones, límites de puente y compuerta de pausa |
| [Guía de despliegue](docs/deployment.md) | Binarios precompilados, Docker Compose, comprobaciones de salud y aislamiento |
| [Matriz de soporte](docs/support-matrix.md) | Plataformas verificadas, versiones de clientes y cobertura |
| [Firma de Android](mobile/android/SIGNING.md) | Firma sin conexión del APK, huella del certificado fijado y verificación de checksum |
| [Política de seguridad](SECURITY.md) | Modelo de amenazas, aislamiento de credenciales y reporte de vulnerabilidades |
| [Guía de contribución](CONTRIBUTING.md) | Flujo de desarrollo, convenciones y lista de verificación para PR |

## Contribución y comunidad

Las contribuciones son bienvenidas: nuevos adaptadores de conexión para más clientes de programación con IA, pruebas de borde de traducción entre protocolos y SSE, o mejoras en la documentación en los 8 idiomas.

Antes de abrir un pull request, ejecuta las comprobaciones locales:

```sh
cargo fmt --check && cargo test --locked
```

- Comparte tu configuración o abre un debate en [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions).
- Reporta errores o sugiere mejoras en [GitHub Issues](https://github.com/wnzai/magpie-rust/issues).
- Consulta [`CONTRIBUTING.md`](CONTRIBUTING.md) para ver las pautas completas.

## Proyectos relacionados y agradecimientos

> **Gracias al proyecto original:** Gran reconocimiento a [@yetone](https://github.com/yetone) y a **[yetone/magpie](https://github.com/yetone/magpie)** (51K★) por crear el flujo unificado de pools para agentes. Magpie-Rust es una reescritura independiente en Rust puro: 17× más compacta (`6.7 MiB`), protección anti-doble-cobro en `5xx`, presupuestos anti-bucle y parada móvil en un toque.

Más proyectos de [@wnzai](https://github.com/wnzai):

- **[UnRattle](https://github.com/wnzai/unrattle)** ([unrattle.online](https://unrattle.online/)) — Convierte Anthropic Rattle (`.rt`) en proyectos Rust Cargo idiomáticos en milisegundos (WASM en navegador + CLI offline).
- **[Curtain](https://github.com/wnzai/curtain)** — Observa y enmascara lo que ven los agentes de control en tu pantalla Mac.
- **[Parachute](https://github.com/wnzai/parachute)** — Censura automáticamente textos y capturas privadas en local antes de enviarlos a la IA y detecta inyecciones ocultas.
- **[PortaPlug](https://github.com/wnzai/portaplug)** — Convierte y ejecuta plugins de OpenAI/Codex en Claude Code, Cursor y OpenCode.

Comunidad · [LINUX DO](https://linux.do/)

[Más herramientas ↗](https://github.com/wnzai) · [PixelPatch](https://github.com/wnzai/pixelpatch) · [Kerf3D](https://github.com/wnzai/kerf3d)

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

### **¿Te resultó útil? ¡Déjanos una ⭐ Star en GitHub!**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>Licencia MIT · Rust puro · Cero telemetría · Proyecto independiente (sin afiliación con yetone/magpie) · <a href="https://github.com/wnzai">@wnzai</a></sub>

</div>

## Licencia

[MIT](LICENSE)
