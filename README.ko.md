<div align="center">

<img src="assets/logo-mark.svg" width="72" alt="Kestrel" />

# Kestrel

**Claude Code·OpenAI Codex·OpenCode 전용 초경량 로컬 Rust 게이트웨이 — [Magpie](https://github.com/yetone/magpie)의 경량 단일 바이너리 대안.**

`3.90 MiB` 단일 바이너리 · 유휴 RAM `3.8 MiB` · JSON `+61 µs` / SSE `+91 µs` p50 *(v0.5.0 로컬 mock 실측 기준)* · 모델 목록 드리프트 제로 · 텔레메트리 없음

[**공식 웹사이트**](https://wnzai.github.io/kestrel/) · [Mac (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg) · [Windows (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi) · [Linux (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage) · [Android (.apk)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk) · [v0.6.0 릴리스 노트](docs/releases/v0.6.0.md) · [일시정지 데모(시뮬레이션)](https://wnzai.github.io/kestrel/?lang=ko#live-demo)

[![Release v0.6.0](https://img.shields.io/badge/release-v0.6.0-0969da?style=flat-square)](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) [![CI](https://github.com/wnzai/kestrel/actions/workflows/ci.yml/badge.svg)](https://github.com/wnzai/kestrel/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-57606a?style=flat-square)](LICENSE) [![GitHub Stars](https://img.shields.io/github/stars/wnzai/kestrel?style=flat-square)](https://github.com/wnzai/kestrel/stargazers)

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop v0.6.0 실제 화면: Claude Code, Codex, OpenCode의 복원 가능한 연결/해제, 장애 조치 기록, 작업별 예산, 전달 및 로컬 차단 요청 표시." width="960" />
</picture>

<sub>Kestrel Desktop v0.6.0 실제 UI 캡처(라이트/다크 지원, 로컬 mock 상태 데이터로 렌더링 — 유료 업스트림 실호출 아님). Claude Code, Codex, OpenCode 연결/해제, 작업별 예산, 중복·한도 초과 요청의 로컬 차단을 한 화면에 보여줍니다.</sub>

</div>

### 핵심 하이라이트

자체 업스트림 API나 백업 엔드포인트로 **Claude Code**, **OpenAI Codex**, **OpenCode**를 함께 쓰면서 무거운 프록시 없이 로컬 보호 장치를 두고 싶은 개발자를 위해 설계되었습니다.

- **OpenAI ↔ Anthropic 양방향 프로토콜 변환:** 동일 프로토콜 경로는 원본 그대로 통과시키고, 명시적 `/bridge/v1/*` 경로로 Anthropic Messages ↔ OpenAI Chat Completions 및 무상태 OpenAI Responses → Anthropic Messages를 변환합니다(JSON·SSE, fail-closed, 자격 증명 완전 격리).
- **작업별 예산 및 무한 루프 중복 차단:** 요청 본문 바이트 상한, `X-Kestrel-Task-Id`별 요청 수·바이트 한도, 중복 차단 창으로 폭주 루프를 로컬에서 즉시 차단합니다(`HTTP 400`, `x-should-retry: false`).
- **안전한 멱등 503 자동 장애 조치:** 독립 대상 API 키, `--shared-idempotency`, 비어 있지 않은 `Idempotency-Key`가 모두 있을 때만 순차 백업 및 크로스 프로토콜 `503` 전환을 수행하며 스트림 시작 후에는 절대 재시도하지 않습니다.
- **원클릭 무손실 연결/복원(`.kestrel.bak`):** Claude Code·Codex·OpenCode를 `127.0.0.1:8787`로 통합 연결하고 `.kestrel.bak`으로 자동 백업하며 `kestrel disconnect`로 바이트 단위 원복이 가능합니다.
- **데스크톱 트레이 + 모바일 원격 차단기:** Tauri 2 데스크톱·트레이와 LAN HTTPS PWA 및 오프라인 정식 서명 Android APK(`v0.6.0`)로 진행 중인 요청은 유지한 채 새 요청만 로컬에서 일시정지(`HTTP 503`)합니다.

### 아키텍처

```mermaid
flowchart LR
    Clients["Claude Code / OpenAI Codex / OpenCode"] -->|"127.0.0.1:8787"| Gateway["Kestrel 로컬 게이트웨이 (127.0.0.1:8787: 작업별 예산 + 중복 차단 + 양방향 프로토콜 변환)"]
    Gateway -->|"전달 / 브리지 / 안전한 503 장애 조치"| Upstream["주 / 백업 업스트림 API"]
    Control["데스크톱 트레이 / Android 원격 일시정지"] -.->|"일시정지 / 재개 게이트"| Gateway
```

### 한눈에 비교하기

| 비교 항목 | 3개 클라이언트 설정 수동 편집 | 무거운 프록시 / [Magpie](https://github.com/yetone/magpie) | Kestrel (로컬 Rust 게이트웨이) |
| --- | --- | --- | --- |
| **크기 및 단일 바이너리** | 없음 (설정 파일 3곳 분산) | 다기능 프록시 스택 (모델 카탈로그, 플러그인 / MCP Hub 등) | **단일 Rust 바이너리 (`3.90 MiB`, 유휴 RAM `3.8 MiB`, v0.5.0 mock `+61–91 µs` p50)** |
| **모델 목록 드리프트** | 클라이언트별 개별 관리 | 별도 모델 카탈로그·분류기 동기화 지연 가능 | **드리프트 제로 — 업스트림 모델 ID와 `/v1/models` 원형 전달** |
| **OpenAI ↔ Anthropic 양방향 브리지** | 미지원 (각 클라이언트 고유 API 고정) | 카탈로그 기반 다중 공급자 라우팅 및 변환 | **무상태 양방향 Messages ↔ Chat 및 Responses → Messages (`/bridge/v1/*`, fail-closed, 키 격리)** |
| **작업별 예산 및 루프 차단** | 없음 (무한 루프가 업스트림 직접 호출) | 프록시 플러그인 또는 별도 구성 의존 | **요청/작업별 바이트·횟수 상한 + 중복 창 차단 기본 내장 (`HTTP 400`)** |
| **안전한 503 장애 조치** | 수동 편집 후 재시작 | 프록시 정책 기반 자동 라우팅/재시도 | **독립 키 + `--shared-idempotency` + `Idempotency-Key` 조건의 안전한 순차/크로스 프로토콜 `503` 전환** |
| **복원 가능한 `.kestrel.bak` 연결** | 3개 파일 수동 수정, 기존 설정 분실 위험 | 수동 또는 프록시 전용 클라이언트 설정 | **원클릭 `connect` / `disconnect` (`.kestrel.bak` 자동 백업 및 바이트 단위 복원) + `kestrel doctor`** |
| **데스크톱 트레이 + Android 원격 차단** | CLI 프로세스 수동 종료 | 웹 대시보드 / 프록시 UI | **Tauri 2 데스크톱 + 트레이 + LAN HTTPS PWA 및 정식 서명 Android APK 원격 일시정지** |

### 가장 빠른 체험 경로

1. **데스크톱 앱(v0.6.0):** [macOS arm64 (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg), [Windows x64 (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi), [Linux x64 (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage)를 내려받으세요(미서명 설치 파일이므로 [Releases](https://github.com/wnzai/kestrel/releases/tag/v0.6.0)의 `SHA256SUMS.txt`를 검증하세요). 앱에서 `Running on 127.0.0.1:8787`을 확인한 뒤 Claude Code, Codex, OpenCode의 **Connect**를 누르세요(**Disconnect**로 언제든 복원).
2. **CLI(macOS arm64 / Linux x86_64):**
   ```sh
   curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/v0.6.0/scripts/install.sh | sh -s -- v0.6.0
   kestrel init --upstream http://127.0.0.1:8080 && kestrel up
   kestrel connect codex && kestrel doctor   # 복원: kestrel disconnect codex && kestrel down
   ```
   *(Codex에 이미 사용자 지정 공급자가 있으면 `OPENAI_API_KEY`와 함께 `codex --profile kestrel`을 사용하세요.)*
3. **AI 에이전트에게 한 문장으로 설치 요청:**
   > github.com/wnzai/kestrel 에서 Kestrel을 설치하고 체크섬을 대조한 뒤 내 업스트림과 클라이언트를 물어보고 init과 up을 실행하고 종료된 클라이언트를 연결한 후 유료 API 없이 healthz와 status로 확인해 줘.

> [!NOTE]
> **일시정지 시뮬레이션과 실제 요청 구분:** [웹사이트의 일시정지/재개 인터랙티브 데모](https://wnzai.github.io/kestrel/?lang=ko#live-demo)(및 위 데스크톱 스크린샷의 mock 상태 데이터)는 순수 시뮬레이션으로, 내 컴퓨터에 연결하거나 외부 요청을 보내지 않습니다. 로컬 `127.0.0.1:8787`에서 `kestrel`을 실행하면 **허용된 실제 요청**은 클라이언트의 API 키(`x-api-key` 또는 `Authorization`) 그대로 설정한 업스트림에 전달되고, **예산 초과·중복·일시정지 중 요청**은 업스트림을 호출하지 않고 로컬에서 거부됩니다.

[웹사이트](https://wnzai.github.io/kestrel/?lang=ko) · [빠른 시작](#start) · [Kestrel Desktop](#desktop) · [문제 해결](#help) · [성능 측정](#performance) · [릴리스](https://github.com/wnzai/kestrel/releases) · [토론](https://github.com/wnzai/kestrel/discussions) · [변경 이력](CHANGELOG.md) · [기여 안내](CONTRIBUTING.md) · [보안 정책](SECURITY.md)

## [Magpie](https://github.com/yetone/magpie)보다 범위를 좁힌 이유

모델 이름과 /v1/models를 그대로 전달합니다. 동기화 문제가 생길 수 있는 별도 카탈로그, 플러그인 마켓, MCP Hub, 자동 분류기는 없습니다. 기본 API 하나로 시작하고 필요할 때만 프로토콜별로 분리하세요.

데스크톱과 CLI가 같은 연결 설정을 사용합니다. 클라이언트를 닫고 연결하면 각 파일에 .kestrel.bak 백업과 .kestrel.json 표시를 만듭니다. 해제 시 원본을 복원하거나 새 파일을 삭제합니다. 추가 변경은 직접 병합하세요. doctor로 포트, TCP 지연 시간과 연결 설정을 확인합니다. --home DIR로 격리할 수 있습니다.

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel connect all
kestrel doctor
kestrel serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`kestrel connect <claude|codex|opencode|all>` · `kestrel disconnect <claude|codex|opencode|all>` · `kestrel doctor --home DIR`

| CLI | 환경 변수 | API |
| --- | --- | --- |
| `--anthropic-upstream` | `KESTREL_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `KESTREL_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `KESTREL_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `KESTREL_ANTHROPIC_API_KEY` | Anthropic 전달 전용 독립 키 (CLI/환경 변수만 허용, `kestrel.env` 미저장) |
| `--openai-api-key` | `KESTREL_OPENAI_API_KEY` | OpenAI 전달 전용 독립 키 (CLI/환경 변수만 허용, `kestrel.env` 미저장) |
| `--shared-idempotency` | `KESTREL_SHARED_IDEMPOTENCY` | 비어 있지 않은 `Idempotency-Key`가 있는 POST의 안전한 장애 조치 허용 |

연결 실패, 시간 초과, HTTP 429/5xx 또는 명시적 할당량 소진(402/422)에만 순서대로 전환합니다. 스트림 시작 후나 빈 HTTP 200에는 전환하지 않습니다. 시간 초과 시에도 원래 서버에서 처리했을 수 있습니다. **신뢰하는 서버만 지정하세요. 시도하는 각 서버에 원래 본문과 Authorization 또는 x-api-key가 전달됩니다. 원격 측정은 없습니다.** POST 전송 후 전환하려면 --shared-idempotency 및 신뢰하는 서버 간 Idempotency-Key 중복 제거가 필요합니다.

`GET /kestrel/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.6.0 릴리스 노트](docs/releases/v0.6.0.md) (양방향 Chat ↔ Messages 및 무상태 Responses 브리지, SSE 검증, 503 안전 전환, 정식 서명 Android APK)


- **사용 한도** — 요청별 본문 크기와 X-Kestrel-Task-Id별 총 바이트 및 요청 수를 제한합니다. HTTP 400의 error.message에 조정할 옵션을 표시하고 reason, estimate, limit을 반환합니다.
- **중복 차단** — 일정 시간 안에 메서드, 경로, 쿼리, 인증 정보, 작업, 본문이 같은 요청이 한도를 넘으면 전달 전에 차단합니다(duplicate_request).
- **JSON / SSE** — JSON과 SSE의 바이트 순서를 유지합니다. 도구 호출 증분 없이 tool_calls로 끝나거나 업스트림 연결이 끊기면 스트림을 오류로 종료합니다. 스트리밍 시작 후에는 재시도하지 않습니다.

> 한도는 요청 수와 본문 바이트로 계산합니다. 출력 바이트와 보고된 토큰은 통계에만 사용합니다. 추정치는 청구액이나 절감액을 뜻하지 않습니다. 재시작하면 초기화됩니다. 작업과 활성 해시를 각각 최대 4096개 보관합니다. 자체 인증이나 부하 분산은 없습니다.



<a id="start"></a>

## 빠른 시작

### 1. 설치

Linux x86_64 · macOS arm64 — 최신 릴리스를 .sha256으로 검증하고 ~/.local/bin에 설치합니다.

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/main/scripts/install.sh | sh
kestrel --version
```

필요하면 출력된 `export PATH=...`로 `~/.local/bin`을 추가하세요. 버전 고정 예시 `... | sh -s -- v0.6.0`

Windows x86_64 — ZIP과 .sha256을 내려받아 Get-FileHash로 검증하세요. [배포 안내](docs/deployment.md#install-a-github-release)

안정 버전 Rust와 Cargo로 소스 빌드 — `cargo install --locked --git https://github.com/wnzai/kestrel`

### 2. 설정 및 시작

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init`은 `~/.config/kestrel/kestrel.env`와 같은 디렉터리에 Codex 프로필과 OpenCode 설정도 만들고 다음 단계를 안내합니다. 클라이언트가 `/v1/...`을 보내므로 기본 URL 끝에 `/v1`을 붙이지 마세요. `kestrel serve`는 요청마다 stderr에 JSON 한 줄을 기록합니다.

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz의 200 ok는 게이트웨이 실행 상태만 나타냅니다. 업스트림과 인증 정보는 검사하지 않습니다.

모델 이름과 /v1/models를 그대로 전달합니다. 동기화 문제가 생길 수 있는 별도 카탈로그, 플러그인 마켓, MCP Hub, 자동 분류기는 없습니다. 기본 API 하나로 시작하고 필요할 때만 프로토콜별로 분리하세요.



### 3. 클라이언트 연결

신뢰하는 서버만 지정하세요. 시도하는 각 서버에 원래 본문과 Authorization 또는 x-api-key가 전달됩니다. 원격 측정은 없습니다.

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

생성한 프로필을 Codex 설정 디렉터리로 복사하세요.

```sh
cp ~/.config/kestrel/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/kestrel.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile kestrel
```

`codex.config.toml`

```toml
model = "gpt-5.5"
model_provider = "kestrel"

[model_providers.kestrel]
name = "Kestrel"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`)

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/kestrel/opencode.json opencode
```

또는 아래 `provider.kestrel`을 프로젝트의 `opencode.json`에 병합하세요.

```json
{
  "$schema": "https://opencode.ai/config.json",
  "provider": {
    "kestrel": {
      "npm": "@ai-sdk/openai-compatible",
      "name": "Kestrel",
      "options": { "baseURL": "http://127.0.0.1:8787/v1", "apiKey": "{env:OPENAI_API_KEY}" },
      "models": { "gpt-5.5": { "name": "gpt-5.5" } }
    }
  },
  "model": "kestrel/gpt-5.5"
}
```

Codex와 OpenCode에는 `kestrel init --model <name>`으로 업스트림이 지원하는 모델을 지정하세요. 다음 버전에서 로컬 모의 서버로 도구 호출을 포함한 스트리밍을 검증했습니다.

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### 작업별 한도

`X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` — ID와 인증 정보로 작업을 구분합니다. ID가 없어도 본문 크기 제한과 중복 검사는 적용됩니다. 헤더는 한 번만 보내세요.

| CLI | X-Kestrel-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

### Docker

Compose는 호스트 루프백(127.0.0.1:8787)에만 포트를 엽니다. 컨테이너에서 연결 가능한 업스트림을 지정하세요. 외부 공개 전에는 인증과 TLS를 추가하세요.

```sh
git clone https://github.com/wnzai/kestrel.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[배포 안내](docs/deployment.md) · [지원 플랫폼](docs/support-matrix.md) · [아키텍처](docs/architecture.md)

<a id="desktop"></a>

## Kestrel Desktop

[`app/`](app/) — Tauri 2에서 같은 kestrel 실행 파일을 시작하거나 중지하고 kestrel init과 같은 설정을 저장합니다. 연결 명령을 복사하고 한도와 중복 감지 기간을 조정할 수 있습니다. 대시보드는 매초 GET /kestrel/status로 작업별 한도, 연결 상태, p50/p99 지연 시간과 최근 요청을 확인합니다. 차단된 요청은 사유와 함께 빨간색으로 표시합니다. 시스템 테마를 따르며 상단에서 8개 언어를 선택할 수 있습니다.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop · 대시보드" width="900" />
</picture>

[Kestrel Desktop v0.6.0](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

설치 파일에 서명이 없어 macOS Gatekeeper와 Windows SmartScreen에서 경고가 표시될 수 있습니다.

### 로컬 빌드

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — 창을 열지 않고 UI를 검사하며 스크린샷에는 모의 데이터와 헤드리스 Chrome을 사용합니다. `app/src-tauri`에서 `cargo test`로 실제 실행 파일의 초기화, 시작, 상태 조회, 중지를 검사합니다.

### `GET /kestrel/status`

클라이언트와 `Host`가 모두 루프백이어야 합니다. 그 외에는 DNS 리바인딩 방지를 위해 `403`을 반환합니다. 키, 본문, 쿼리, 모델 출력은 제외합니다. TCP 검사는 10초 간격이며 지연 시간은 전달한 요청만, 기록은 최근 200건만 포함합니다.

- `version`, `uptime_s`, `config` (`listen`, `upstream`, 사용 한도)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`

<a id="help"></a>

## 문제 해결

클라이언트가 429를 속도 제한으로 간주해 재시도하거나 사유를 숨기므로 거부 시 400을 사용합니다. `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | 원인과 조치 |
| --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | 설정이 없습니다. `kestrel init --upstream <URL>` · `KESTREL_UPSTREAM` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | 포트가 사용 중입니다. 기존 프로세스를 중지하거나 포트와 클라이언트 URL을 변경하세요. `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | 끝의 `/v1`을 제거하세요. `--upstream` |
| `upstream_unreachable` · stderr → `502 Kestrel: could not connect to the upstream ...` | 업스트림을 시작하거나 URL을 수정하세요. 재시도 예시 `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | 대화를 요약하거나 한도를 늘리세요(Claude Code 첫 요청만 약 90 KB). `--max-request-bytes` ≤ 64 MiB |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | 작업 한도를 소진했습니다. 새 ID를 쓰거나 한도를 늘리세요. `X-Kestrel-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | 2초 안에 같은 본문이 4번 전송됐습니다. 재시도 루프를 점검하고 한도를 높이거나 검사를 끄세요. `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | 헤더 값과 중복 여부를 확인하세요. `X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## 성능 측정

Apple M5에서 즉시 응답하는 로컬 모의 서버로 측정했습니다. 모델 처리 시간은 제외했습니다. 그림은 요청 흐름을 설명합니다. 릴리스 빌드에서 프로세스 내 모의 서버에 직접 또는 Kestrel을 통해 연결한 3회 측정의 중앙값입니다. SSE 이벤트마다 별도 청크를 사용합니다.

Apple M5 (10코어) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.6.0 ↗](docs/releases/v0.6.0.md#local-verification)

| API | p50 직접 연결 | p50 Kestrel | p99 직접 연결 | p99 Kestrel | 처리량 (직접 연결) | 처리량 (Kestrel) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

기본 설정에서 200회 예열 후 2000회 순차 측정했습니다. 처리량은 동시 연결 32개로 5초간 측정했습니다. 기본값은 2초에 4096종(초당 약 2000개)을 넘으면 거부하므로 중복 검사를 껐습니다. `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.8 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## 설정

설정 우선순위(높은 순) — CLI → `KESTREL_*` → `$KESTREL_CONFIG` (`~/.config/kestrel/kestrel.env`, `KEY=VALUE`) · `kestrel serve --help`

| 옵션 | 환경 변수 | 기본값 |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | 필수 |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000 (0이면 해제) |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

## 개인정보 보호 및 제한

- stderr JSON 로그(request, response_usage)에 쿼리, 본문, 프롬프트, 모델 텍스트, 인증 정보, 원본 작업 ID를 남기지 않습니다.
- 연결 실패, 시간 초과, HTTP 429/5xx 또는 명시적 할당량 소진(402/422)에만 순서대로 전환합니다. 스트림 시작 후나 빈 HTTP 200에는 전환하지 않습니다. 시간 초과 시에도 원래 서버에서 처리했을 수 있습니다. POST 전송 후 전환하려면 --shared-idempotency 및 신뢰하는 서버 간 Idempotency-Key 중복 제거가 필요합니다.
- 사용량 분석은 압축하지 않은 JSON의 첫 1 MiB까지만 수행합니다. SSE 이벤트는 최대 1 MiB이며 압축 시 unsupported_sse_encoding을 반환합니다.
- HTTP → `x-kestrel-estimate-bytes`, `x-kestrel-limit-bytes` · `X-Kestrel-Task-Id` → `x-kestrel-task-requests`, `x-kestrel-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## 테스트

```sh
cargo test --offline --locked
```

의존성을 설치하면 인터넷이나 모델 없이 실제 클라이언트 요청을 재생해 테스트합니다. [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## 정적 사이트 및 이미지 재생성

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

외부 글꼴, 외부 스크립트, 추적기를 사용하지 않습니다.

[Image 2.5](assets) · `icon.png` · `hero-light.webp` · `hero-dark.webp` · `social-preview.png` · `desktop-demo.gif`

- `python3 scripts/brand/hero.py`
- `sh scripts/brand/export.sh` (Chrome)
- `python3 -I scripts/brand/demo.py target/release/kestrel assets/demo.svg`

[MIT](LICENSE)
