<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<a href="https://wnzai.github.io/magpie-rust/?lang=ko">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**API 키 사용자를 위한 6.7 MiB 안전벨트.**

<a href="https://wnzai.github.io/magpie-rust/?lang=ko">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — API 키 사용자를 위한 6.7 MiB 안전벨트: 17배 경량, 4.6 MiB RAM, +61 µs p50, 429 자동 전환, 휴대폰 긴급 정지" />
</picture>
</a>

### **새벽 2시 Claude Code가 `429`로 멈추거나, 에이전트 무한 루프가 밤새 API 요금을 태워 버립니다.**

**Magpie-Rust는 API 키 사용자를 위한 `6.7 MiB` 순수 Rust 안전벨트**(**17배 경량**, `4.6 MiB` 유휴 RAM, `+61 µs` p50)입니다. `magpie-rust setup` 한 번으로 Claude Code / Codex / OpenCode / Gemini CLI를 연결하고 `429`·`usage` 라우팅, 메모리 내 프라이버시 마스킹, 비용 추적, `5xx` 중복 과금 방지, 휴대폰 긴급 정지를 바로 쓸 수 있습니다.

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.2) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.2.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 웹사이트](https://wnzai.github.io/magpie-rust/?lang=ko)** · **[🕹️ 라이브 데모](https://wnzai.github.io/magpie-rust/?lang=ko#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-android-v0.12.2-vc36-release.apk)** · **[⭐ Star](https://github.com/wnzai/magpie-rust)**

**[설치 없이 체험](https://wnzai.github.io/magpie-rust/#live-demo) · [첫 실행 및 보안 경고](docs/first-run.md)**

```sh
brew install wnzai/tap/magpie-rust
# 또는: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- v0.12.2
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=ko#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Magpie-Rust 인터랙티브 무대(시뮬레이션): 에이전트 provider/model 연결, 429 페일오버, 프로파일 전환, 할당량 막대, 루프 차단, 휴대폰 PAUSE 버튼." />
</picture>
</a>

<sub>웹사이트 무대의 시뮬레이션 데모(로컬 연결·유료 호출 없음) — <a href="https://wnzai.github.io/magpie-rust/?lang=ko#live-demo">브라우저에서 직접 체험하기 ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="에이전트 → 127.0.0.1:8787의 magpie-rust → 429 자동 전환, OpenAI ↔ Anthropic 브리지, 휴대폰 긴급 정지가 있는 프로바이더 풀." width="960" />
</picture>

</div>

### 왜 Magpie-Rust인가요

| 항목 | 🦀 **Magpie-Rust (`v0.12.2`)** | 🐦 **[Magpie](https://github.com/yetone/magpie) (`v0.1.7254`)** | 😵 **직접 호출 / 수동 키** |
| :--- | :--- | :--- | :--- |
| **구독 로그인 (ChatGPT Pro / Claude Max)** | `auth import` + 구독 패스스루 (동일 에이전트 자체 구독 그대로 사용 + 안전벨트 + `429` API 키 폴백; 약관상 에이전트 간 공유 미지원) | ✅ 에이전트 간 구독 공유 | ❌ |
| **CLI 바이너리 (macOS arm64)** | **`6.7 MiB`** 순수 Rust (**17배 경량**) | `111.1 MiB` Go 바이너리 | — |
| **데스크톱 DMG (macOS)** | **`6.1 MiB`** Tauri 2 DMG (**7.4배 경량**) | `44.5 MiB` DMG | — |
| **유휴 / 부하 후 RAM** | **`4.6 MiB`** 유휴 · **`5.6 MiB`** 부하 후 | Go 런타임 + GUI | — |
| **추가 p50 지연** | **`+61 µs`** JSON · **`+91 µs`** SSE (Apple M5) | 로컬 Go 프록시 | `0 µs` |
| **Magpie 스타일 CLI 명령어** | ✅ `claude`/`codex`/`opencode`/`gemini`, `group`, `save`/`use`, `quota` | ✅ 네이티브 | ❌ 수동 편집 |
| **실제 Claude Code & Codex 0.179.0** | ✅ [`tests/clients.rs`](tests/clients.rs) 검증 | ✅ 네이티브 | 기본 API만 |
| **`429` 자동 전환 & 교차 프로토콜** | ✅ 자동 전환 + fail-closed OpenAI ↔ Anthropic 브리지 | ✅ 내장 | ❌ 429에서 중단 |
| **`5xx` 중복 과금 방지** | ✅ 기본 안전 (`Idempotency-Key` / `--failover-on-5xx`) | 일반 재시도 | ❌ 클라이언트 의존 |
| **작업별 루프 방지 예산** | ✅ 로컬 `HTTP 400` + 중복 창 차단 (`X-Magpie-Task-Id`) | ❌ 없음 | ❌ 무한 루프 과금 |
| **휴대폰 원탭 긴급 정지** | ✅ LAN HTTPS PWA + `~80 KiB` 서명 APK → `HTTP 503` | ❌ 없음 | ❌ 원격 차단 불가 |
| **바이트 단위 설정 복원** | ✅ 무손실 `.magpie-rust.bak` (레거시 `.magpie-rust.bak` 복원 지원) | 설정 덮어쓰기 | ❌ 수동 백업 |
| **프라이버시 마스킹** | ✅ `magpie-rust privacy on` (안정 플레이스홀더, JSON/SSE/교차 프로토콜 복원, 메모리 전용) | ✅ 내장 | ❌ 원문 그대로 전송 |
| **비용 추적** | ✅ 내장 단가표 + `price set` 재정의, `quota` USD 비용 열 | ✅ 내장 | ❌ 콘솔에서 수동 확인 |
| **`usage` 라우팅** | ✅ `failover` / `round-robin` / `usage` (최소 사용량 우선) | ✅ 내장 | ❌ 수동 전환 |
| **LAN 공유 + 호출자별 한도** | ✅ `magpie-rust share on` + `key add` (SHA-256 해시, 일간 토큰/월간 USD 한도 → `429`, `/api/status` 인증) | ✅ 내장 | ❌ 원본 API 키 공유 |
| **`pace` 라우팅** | ✅ `routing=pace` (`잔여 한도 / 리셋까지 남은 시간` 순 배분, `--quota-limit` / `--quota-reset`) | ✅ 내장 | ❌ 수동 전환 |
| **추천 대상 (Who it's for)** | API 키·코딩 플랜(GLM/Kimi/DeepSeek)·로컬 모델로 429 중단과 폭주 과금을 막고 싶은 개발자 | 로그인된 ChatGPT Pro / Claude Max / Copilot 구독을 묶어 쓰고 싶은 사용자 | 단일 키, 소량 수동 실행 |

<sub>**재현 가능한 출처:** 바이너리·설치 파일 크기는 `gh release view v0.12.2` 및 `gh api repos/yetone/magpie/releases/latest`(`v0.1.7254`) 기준; 지연·RSS는 Apple M5 `v0.5.0` 로컬 mock 벤치마크(`cargo run --release --locked --example overhead -- target/release/magpie-rust`).</sub>

> **적용 범위 및 구독 패스스루:** API 키, 키 기반 코딩 플랜(GLM·Kimi·DeepSeek 등), 로컬 모델을 위해 설계되었으며 **동일 에이전트 구독 패스스루**(`magpie-rust claude passthrough`: 자체 구독에 루프 방지 예산·휴대폰 정지·선택적 `429` API 키 폴백 적용)를 지원합니다.
>
> 로그인한 CLI의 OAuth 자격 증명은 `magpie-rust auth import codex`로 가져옵니다(`claude`, `gemini`도 지원). 토큰은 `~/.config/magpie-rust/magpie.json`(Unix 권한 0600)에 저장됩니다. `magpie-rust auth status`로 상태를 확인하고 계정에서 사용 가능한 모델을 선택하세요. 예시 `magpie-rust codex codex-oauth/gpt-5.6-luna`.

### 한 줄로 설치

```sh
brew install wnzai/tap/magpie-rust
# 또는: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
# 계정 추가(키는 환경 변수에만)
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# 요금제를 묶는 페일오버 그룹
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# 에이전트 연결 후 장면 저장
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# 시작, 진단, 사용량 원장 확인
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

macOS arm64 / Linux x86_64. 스크립트가 `.sha256`을 검증한 뒤 `magpie-rust`(호환 별칭 `magpie-rust` 포함)를 `~/.local/bin`에 설치합니다. Windows는 Releases에서 `.zip`을 받으세요.

### 🤖 AI 에이전트에게 맡기기

> github.com/wnzai/magpie-rust에서 `brew install wnzai/tap/magpie-rust` 또는 체크섬 검증 스크립트로 magpie-rust를 설치해 줘. `magpie-rust provider add`로 프로바이더를 추가하고 페일오버 그룹을 만든 뒤 `magpie-rust claude group/<name>`으로 에이전트를 연결해. `magpie-rust up`과 `magpie-rust doctor`를 실행하고, 유료 요청 없이 `magpie-rust quota`를 보여 줘.

### 다운로드 (v0.12.2)

| macOS | Windows | Linux | Android 차단기 |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-android-v0.12.2-vc36-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/SHA256SUMS.txt) |

> [!TIP]
> **macOS 격리 없는 한 줄 설치(더블클릭 즉시 실행):** `curl` 다운로드는 quarantine 속성이 붙지 않습니다:
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- --desktop v0.12.2
> ```
> 브라우저로 `.dmg`를 받은 경우(ad-hoc 서명, Apple 공증 미적용): **macOS 15+**에서는 한 번 실행을 시도한 뒤 **시스템 설정 → 개인정보 보호 및 보안 → 확인 없이 열기**를 선택하세요(macOS 11–14는 우클릭 → 열기).

> [!NOTE]
> **솔직한 안내:** 웹사이트 스테이지, GIF, 스크린샷은 시뮬레이션 또는 모의 데이터이며 사용자 컴퓨터에 접속하지 않습니다. 레거시 `MAGPIE_RUST_*`, `X-Magpie-Task-Id`, `.magpie-rust.bak`, `magpie-rust` 별칭도 계속 호환됩니다.

## [Magpie](https://github.com/yetone/magpie)보다 범위를 좁힌 이유

모델 이름과 /v1/models를 그대로 전달합니다. 동기화 문제가 생길 수 있는 별도 카탈로그, 플러그인 마켓, MCP Hub, 자동 분류기는 없습니다. 기본 API 하나로 시작하고 필요할 때만 프로토콜별로 분리하세요.

데스크톱과 CLI가 같은 연결 설정을 사용합니다. 클라이언트를 닫고 연결하면 각 파일에 .magpie-rust.bak 백업과 .magpie-rust.json 표시를 만듭니다. 해제 시 원본을 복원하거나 새 파일을 삭제합니다. 추가 변경은 직접 병합하세요. doctor로 포트, TCP 지연 시간과 연결 설정을 확인합니다. --home DIR로 격리할 수 있습니다.

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | 환경 변수 | API |
| --- | --- | --- |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | Anthropic 전달 전용 독립 키 (CLI/환경 변수만 허용, `magpie-rust.env` 미저장) |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | OpenAI 전달 전용 독립 키 (CLI/환경 변수만 허용, `magpie-rust.env` 미저장) |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | 비어 있지 않은 `Idempotency-Key`가 있는 POST의 안전한 장애 조치 허용 |

연결 실패, 시간 초과, HTTP 429/5xx 또는 명시적 할당량 소진(402/422)에만 순서대로 전환합니다. 스트림 시작 후나 빈 HTTP 200에는 전환하지 않습니다. 시간 초과 시에도 원래 서버에서 처리했을 수 있습니다. **신뢰하는 서버만 지정하세요. 시도하는 각 서버에 원래 본문과 Authorization 또는 x-api-key가 전달됩니다. 원격 측정은 없습니다.** POST 전송 후 전환하려면 --shared-idempotency 및 신뢰하는 서버 간 Idempotency-Key 중복 제거가 필요합니다.

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.12.2 릴리스 노트](docs/releases/v0.12.2.md) (양방향 Chat ↔ Messages 및 무상태 Responses 브리지, SSE 검증, 503 안전 전환, 정식 서명 Android APK)


- **사용 한도** — 요청별 본문 크기와 X-Magpie-Task-Id별 총 바이트 및 요청 수를 제한합니다. HTTP 400의 error.message에 조정할 옵션을 표시하고 reason, estimate, limit을 반환합니다.
- **중복 차단** — 일정 시간 안에 메서드, 경로, 쿼리, 인증 정보, 작업, 본문이 같은 요청이 한도를 넘으면 전달 전에 차단합니다(duplicate_request).
- **JSON / SSE** — JSON과 SSE의 바이트 순서를 유지합니다. 도구 호출 증분 없이 tool_calls로 끝나거나 업스트림 연결이 끊기면 스트림을 오류로 종료합니다. 스트리밍 시작 후에는 재시도하지 않습니다.

> 한도는 요청 수와 본문 바이트로 계산합니다. 출력 바이트와 보고된 토큰은 통계에만 사용합니다. 추정치는 청구액이나 절감액을 뜻하지 않습니다. 재시작하면 초기화됩니다. 작업과 활성 해시를 각각 최대 4096개 보관합니다. 자체 인증이나 부하 분산은 없습니다.



<a id="start"></a>

## 빠른 시작

### 1. 설치

Linux x86_64 · macOS arm64 — 최신 릴리스를 .sha256으로 검증하고 ~/.local/bin에 설치합니다.

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
magpie-rust --version
```

필요하면 출력된 `export PATH=...`로 `~/.local/bin`을 추가하세요. 버전 고정 예시 `... | sh -s -- v0.12.2`

Windows x86_64 — ZIP과 .sha256을 내려받아 Get-FileHash로 검증하세요. [배포 안내](docs/deployment.md#install-a-github-release)

안정 버전 Rust와 Cargo로 소스 빌드 — `cargo install --locked --git https://github.com/wnzai/magpie-rust`

### 2. 설정 및 시작

```sh
magpie-rust init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
magpie-rust serve
```

`magpie-rust init`은 `~/.config/magpie-rust/magpie-rust.env`와 같은 디렉터리에 Codex 프로필과 OpenCode 설정도 만들고 다음 단계를 안내합니다. 클라이언트가 `/v1/...`을 보내므로 기본 URL 끝에 `/v1`을 붙이지 마세요. `magpie-rust serve`는 요청마다 stderr에 JSON 한 줄을 기록합니다.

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

또는 아래 `provider.magpie-rust`을 프로젝트의 `opencode.json`에 병합하세요.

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

Codex와 OpenCode에는 `magpie-rust init --model <name>`으로 업스트림이 지원하는 모델을 지정하세요. 다음 버전에서 로컬 모의 서버로 도구 호출을 포함한 스트리밍을 검증했습니다.

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### 작업별 한도

`X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` — ID와 인증 정보로 작업을 구분합니다. ID가 없어도 본문 크기 제한과 중복 검사는 적용됩니다. 헤더는 한 번만 보내세요.

| CLI | X-Magpie-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

### Docker

Compose는 호스트 루프백(127.0.0.1:8787)에만 포트를 엽니다. 컨테이너에서 연결 가능한 업스트림을 지정하세요. 외부 공개 전에는 인증과 TLS를 추가하세요.

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
MAGPIE_RUST_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[배포 안내](docs/deployment.md) · [지원 플랫폼](docs/support-matrix.md) · [아키텍처](docs/architecture.md)

<a id="desktop"></a>

## Magpie-Rust Desktop

[`app/`](app/) — Tauri 2에서 같은 magpie-rust 실행 파일을 시작하거나 중지하고 magpie-rust init과 같은 설정을 저장합니다. 연결 명령을 복사하고 한도와 중복 감지 기간을 조정할 수 있습니다. 대시보드는 매초 GET /api/status로 작업별 한도, 연결 상태, p50/p99 지연 시간과 최근 요청을 확인합니다. 차단된 요청은 사유와 함께 빨간색으로 표시합니다. 시스템 테마를 따르며 상단에서 8개 언어를 선택할 수 있습니다.

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Magpie-Rust Desktop v0.12.2 실제 화면 (모의 상태 데이터로 렌더링, 실제 유료 호출 아님): 되돌릴 수 있는 클라이언트 연결, 장애 조치 기록, 작업별 예산, 로컬에서 차단된 요청." width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="휴대폰 차단기: 휴대폰에서 새 요청 즉시 중지 (mock.local)" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust Desktop v0.12.2 실제 화면 (모의 상태 데이터로 렌더링, 실제 유료 호출 아님): 되돌릴 수 있는 클라이언트 연결, 장애 조치 기록, 작업별 예산, 로컬에서 차단된 요청.</sub>

[Magpie-Rust Desktop v0.12.2](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.2) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

설치 파일에 서명이 없어 macOS Gatekeeper와 Windows SmartScreen에서 경고가 표시될 수 있습니다.

### 로컬 빌드

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — 창을 열지 않고 UI를 검사하며 스크린샷에는 모의 데이터와 헤드리스 Chrome을 사용합니다. `app/src-tauri`에서 `cargo test`로 실제 실행 파일의 초기화, 시작, 상태 조회, 중지를 검사합니다.

### `GET /api/status`

클라이언트와 `Host`가 모두 루프백이어야 합니다. 그 외에는 DNS 리바인딩 방지를 위해 `403`을 반환합니다. 키, 본문, 쿼리, 모델 출력은 제외합니다. TCP 검사는 10초 간격이며 지연 시간은 전달한 요청만, 기록은 최근 200건만 포함합니다.

- `version`, `uptime_s`, `config` (`listen`, `upstream`, 사용 한도)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`
- `providers`, `groups`, `profiles`, `active_profile`, `agent_routes`, `gate`, `usage_ledger` → 프로바이더 풀, 페일오버 그룹, 프로필, 에이전트 경로, 휴대폰 차단 상태, 사용량 원장 (API 키는 포함하지 않음)

<a id="help"></a>

## 문제 해결

클라이언트가 429를 속도 제한으로 간주해 재시도하거나 사유를 숨기므로 거부 시 400을 사용합니다. `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | 원인과 조치 |
| --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | 설정이 없습니다. `magpie-rust init --upstream <URL>` · `MAGPIE_RUST_UPSTREAM` |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | 포트가 사용 중입니다. 기존 프로세스를 중지하거나 포트와 클라이언트 URL을 변경하세요. `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | 끝의 `/v1`을 제거하세요. `--upstream` |
| `upstream_unreachable` · stderr → `502 Magpie-Rust: could not connect to the upstream ...` | 업스트림을 시작하거나 URL을 수정하세요. 재시도 예시 `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | 대화를 요약하거나 한도를 늘리세요(Claude Code 첫 요청만 약 90 KB). `--max-request-bytes` ≤ 64 MiB |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | 작업 한도를 소진했습니다. 새 ID를 쓰거나 한도를 늘리세요. `X-Magpie-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | 2초 안에 같은 본문이 4번 전송됐습니다. 재시도 루프를 점검하고 한도를 높이거나 검사를 끄세요. `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | 헤더 값과 중복 여부를 확인하세요. `X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## 성능 측정

Apple M5에서 즉시 응답하는 로컬 모의 서버로 측정했습니다. 모델 처리 시간은 제외했습니다. 그림은 요청 흐름을 설명합니다. 릴리스 빌드에서 프로세스 내 모의 서버에 직접 또는 Magpie-Rust을 통해 연결한 3회 측정의 중앙값입니다. SSE 이벤트마다 별도 청크를 사용합니다.

Apple M5 (10코어) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.12.2 ↗](docs/releases/v0.12.2.md#local-verification)

| API | p50 직접 연결 | p50 Magpie-Rust | p99 직접 연결 | p99 Magpie-Rust | 처리량 (직접 연결) | 처리량 (Magpie-Rust) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

기본 설정에서 200회 예열 후 2000회 순차 측정했습니다. 처리량은 동시 연결 32개로 5초간 측정했습니다. 기본값은 2초에 4096종(초당 약 2000개)을 넘으면 거부하므로 중복 검사를 껐습니다. `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.6 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## 설정

설정 우선순위(높은 순) — CLI → `MAGPIE_RUST_*` → `$MAGPIE_RUST_CONFIG` (`~/.config/magpie-rust/magpie-rust.env`, `KEY=VALUE`) · `magpie-rust serve --help`

| 옵션 | 환경 변수 | 기본값 |
| --- | --- | --- |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | 필수 |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000 (0이면 해제) |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |

## 개인정보 보호 및 제한

- stderr JSON 로그(request, response_usage)에 쿼리, 본문, 프롬프트, 모델 텍스트, 인증 정보, 원본 작업 ID를 남기지 않습니다.
- 연결 실패, 시간 초과, HTTP 429/5xx 또는 명시적 할당량 소진(402/422)에만 순서대로 전환합니다. 스트림 시작 후나 빈 HTTP 200에는 전환하지 않습니다. 시간 초과 시에도 원래 서버에서 처리했을 수 있습니다. POST 전송 후 전환하려면 --shared-idempotency 및 신뢰하는 서버 간 Idempotency-Key 중복 제거가 필요합니다.
- 사용량 분석은 압축하지 않은 JSON의 첫 1 MiB까지만 수행합니다. SSE 이벤트는 최대 1 MiB이며 압축 시 unsupported_sse_encoding을 반환합니다.
- HTTP → `x-magpie-estimate-bytes`, `x-magpie-limit-bytes` · `X-Magpie-Task-Id` → `x-magpie-task-requests`, `x-magpie-task-input-bytes`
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

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

- `python3 scripts/brand/hero.py`
- `python3 assets/brand/src/build.py` ([assets/brand](assets/brand/README.md))
- `python3 -I scripts/brand/demo.py target/release/magpie-rust assets/demo.svg`

## 자주 묻는 질문 (FAQ)

<details>
<summary><strong><code>magpie-rust connect</code>를 실행하면 기존 Claude Code / Codex / OpenCode 설정이 망가지지 않나요? 어떻게 원복하나요?</strong></summary>

망가지지 않습니다. 설정 파일을 수정하기 전에 무손실 `.magpie-rust.bak` 백업과 `.magpie-rust.json` 표시 파일을 먼저 기록합니다(연결 전 클라이언트를 종료해 주세요). `magpie-rust disconnect all`을 실행하면 원본 바이트를 그대로 복원하거나 새로 만든 파일을 삭제합니다. 연결 이후 파일을 수동 편집했다면 덮어쓰지 않고 경고합니다.

</details>

<details>
<summary><strong>OpenAI ↔ Anthropic 크로스 프로토콜 브리지나 503 장애 조치 시 API 키가 섞이거나 유출되나요?</strong></summary>

절대 그렇지 않습니다. 동일 프로토콜 경로는 원래의 `Authorization` 또는 `x-api-key`를 해당 업스트림에 그대로 전달하지만, 크로스 프로토콜 브리지(`/bridge/v1/*`)와 `503` 장애 조치는 한 공급자의 키를 다른 공급자로 **결코** 전달하지 않습니다. CLI나 환경 변수로 지정한 독립 키(`--anthropic-api-key` / `--openai-api-key`)만 사용하며, `magpie-rust.env`, `/api/status`, stderr 로그에는 저장하지 않습니다.

</details>

<details>
<summary><strong>휴대폰 차단기에는 클라우드 서버나 계정이 필요한가요?</strong></summary>

아니요, 100% 로컬 LAN에서만 동작합니다. `companion.py`가 로컬 네트워크에서 HTTPS(`:9443`)로 동작하며, 휴대폰이 신뢰하는 로컬 인증서와 120초 일회용 QR 코드/링크로 페어링합니다(24시간 `HttpOnly` 세션, 휴대폰에 공급자 API 키 저장 없음). 게이트웨이 본체는 `127.0.0.1:8787`에 머무르며, `--control-dir`을 명시적으로 켠 경우에만 일시 중지/재개가 활성화됩니다.

</details>

<details>
<summary><strong>Magpie와 비교해 왜 핵심 기능만 남긴 경량 구조인가요?</strong></summary>

Magpie-Rust는 `6.7 MiB` 순수 Rust 단일 바이너리(유휴 RAM `4.6 MiB`, JSON `+61 µs` p50)로서 업스트림 모델 ID와 `/v1/models`를 변경 없이 통과시키는 로컬 안전 계층에 집중합니다. 동기화가 어긋나기 쉬운 모델 카탈로그, 플러그인 마켓, MCP Hub, 자동 분류기를 의도적으로 제외해 유지보수 부담과 장애 지점을 최소화했습니다.

</details>

<details>
<summary><strong>로컬 차단 응답이 429가 아니라 HTTP 400인 이유는 무엇인가요?</strong></summary>

Claude Code, Codex, OpenCode는 `429`를 업스트림 속도 제한으로 판단해 재시도를 반복하거나 사유를 숨기기 때문입니다. `400`과 `x-should-retry: false`를 반환하면 루프를 즉시 멈추고 조정할 플래그를 바로 보여 줍니다. CLI 바이너리(`magpie-rust`), 설정 경로(`~/.config/magpie-rust/`), `.magpie-rust.bak` 백업은 모두 통일되었으며 이전 설정은 첫 실행 시 자동 마이그레이션됩니다.

</details>

## 문서 안내

| 문서 | 설명 |
| --- | --- |
| [릴리스 노트 (`v0.12.2`)](docs/releases/v0.12.2.md) | 양방향 브리지, Responses SSE 검증, 안전한 503 장애 조치, 서명된 Android APK |
| [변경 기록 (CHANGELOG)](CHANGELOG.md) | 버전별 전체 변경 이력 |
| [아키텍처](docs/architecture.md) | 요청 흐름, 가드레일, 브리지 경계, 일시 중지 게이트 |
| [배포 가이드](docs/deployment.md) | 프리빌트 바이너리, Docker Compose, 헬스 체크, 격리 옵션 |
| [지원 매트릭스](docs/support-matrix.md) | 검증된 플랫폼, 클라이언트 버전, 기능 지원 범위 |
| [Android 서명 안내](mobile/android/SIGNING.md) | 오프라인 릴리스 서명, 고정 인증서 지문 및 체크섬 검증 |
| [보안 정책](SECURITY.md) | 위협 모델, 자격 증명 경계 및 취약점 제보 방법 |
| [기여 가이드](CONTRIBUTING.md) | 개발 워크플로, 코드 규칙, PR 체크리스트 |

## 기여 및 커뮤니티

새로운 AI 코딩 클라이언트 연결 어댑터 추가, 크로스 프로토콜 변환 및 SSE 경계 테스트 보강, 8개 언어 문서 개선 등 모든 PR을 환영합니다.

PR을 열기 전에 로컬 검증을 실행해 주세요:

```sh
cargo fmt --check && cargo test --locked
```

- 설정 팁과 활용 사례는 [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions)에서 나눠 주세요.
- 버그 제보와 기능 요청은 [GitHub Issues](https://github.com/wnzai/magpie-rust/issues)로 올려 주세요.
- 자세한 기여 절차는 [`CONTRIBUTING.md`](CONTRIBUTING.md)를 참고해 주세요.

## 관련 프로젝트 및 감사 인사

> **업스트림 감사:** 통합 요금제 풀 워크플로를 개척한 [@yetone](https://github.com/yetone)과 5.1만 스타 **[yetone/magpie](https://github.com/yetone/magpie)**에 감사드립니다. Magpie-Rust는 17배 가벼운 `6.7 MiB` 단일 바이너리, `5xx` 중복 과금 방지, 작업별 루프 방지 예산, 휴대폰 긴급 정지를 더한 독립 순수 Rust 재작성입니다.

[@wnzai](https://github.com/wnzai)의 다른 오픈소스 프로젝트:

- **[UnRattle](https://github.com/wnzai/unrattle)** ([unrattle.online](https://unrattle.online/)) — Anthropic Rattle(`.rt`)을 밀리초 단위로 표준 Rust Cargo 프로젝트로 변환합니다(브라우저 WASM + 오프라인 CLI).
- **[Curtain](https://github.com/wnzai/curtain)** — 컴퓨터 제어 에이전트가 Mac 화면에서 보는 내용을 확인하고 가리는 로컬 감사·마스킹 레이어.
- **[Parachute](https://github.com/wnzai/parachute)** — AI 전송 전 민감 텍스트와 스크린샷을 로컬에서 자동 마스킹하고 숨겨진 프롬프트 인젝션을 탐지합니다.
- **[PortaPlug](https://github.com/wnzai/portaplug)** — OpenAI/Codex 플러그인을 Claude Code, Cursor, OpenCode에서 매끄럽게 변환·실행합니다.

커뮤니티 · [LINUX DO](https://linux.do/)

[다른 도구 ↗](https://github.com/wnzai) · [PixelPatch](https://github.com/wnzai/pixelpatch) · [Kerf3D](https://github.com/wnzai/kerf3d)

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

### **도움이 되었다면 ⭐ Star를 눌러 응원해 주세요!**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>MIT 라이선스 · 순수 Rust · 텔레메트리 없음 · 독립 프로젝트 (yetone/magpie와 무관) · <a href="https://github.com/wnzai">@wnzai</a></sub>

</div>

## 라이선스

[MIT](LICENSE)
