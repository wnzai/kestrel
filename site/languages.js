const translations = {
  "en": {
    "skip": "Skip to content",
    "features": "Features",
    "install": "Install",
    "architecture": "Architecture",
    "privacy": "Privacy and limits",
    "verified": "Benchmarks",
    "release": "Releases",
    "headline": "Ultra-light Rust gateway for Claude Code, OpenAI Codex & OpenCode.",
    "copyInstall": "Copy install command",
    "binary": "Binary",
    "startup": "Startup",
    "idle": "idle",
    "loaded": "after load",
    "custom": "Custom Codex provider",
    "download": "Download",
    "pain1": "A second catalog goes stale",
    "pain2": "Manual edits are easy to lose",
    "pain3": "Retries can hide outages and run up costs",
    "gain1": "Forward the original model ID",
    "gain2": "Back up and restore exact bytes",
    "gain3": "Explicit failover history and local budgets",
    "intro": "Lightweight single-binary Rust alternative to Magpie: OpenAI ↔ Anthropic bridges, per-task budgets, anti-loop blocking, safe idempotent 503 failover, reversible .magpie-rust.bak wiring, and remote phone pause.",
    "budget": "Budget limits",
    "caps": "Limit body bytes per request and total bytes and requests per X-Magpie-Task-Id. HTTP 400 names the flag to change in error.message and includes reason, estimate and limit.",
    "duplicates": "Duplicate blocking",
    "window": "Repeated requests with the same method, path, query, credentials, task and body beyond the window’s allowance are rejected before forwarding (duplicate_request).",
    "stream": "JSON and SSE keep their byte order. A tool_calls finish without tool deltas or a lost upstream connection ends the stream with an error. Streams are never retried.",
    "health": "GET /healthz returns 200 ok when the gateway is running. It does not test the upstream or credentials.",
    "artifacts": "The installers are unsigned. macOS Gatekeeper and Windows SmartScreen may show warnings.",
    "source": "Build from source with stable Rust and Cargo",
    "installer": "The installer checks v0.12.2 against .sha256 and installs it in ~/.local/bin.",
    "windows": "Download the ZIP and .sha256, then verify with Get-FileHash.",
    "guide": "Deployment",
    "platforms": "Supported platforms",
    "flag": "Option",
    "env": "Environment variable",
    "default": "Default",
    "required": "required",
    "disabled": "2,000 (0 disables)",
    "keys": "Only configure trusted destinations. Each attempted server receives the original body and Authorization or x-api-key. No telemetry.",
    "logs": "JSON logs on stderr (request, response_usage) omit query strings, bodies, prompts, model text, credentials and raw task IDs.",
    "limits": "Memory resets on restart. Maximum 4096 tasks and 4096 active digests. No built-in client authentication or load balancing.",
    "usage": "Budgets count requests and body bytes. Output bytes and reported tokens are statistics only. Usage estimates do not represent a bill or guaranteed savings.",
    "encoding": "Uncompressed data only for usage parsing (first 1 MiB of JSON). SSE events must not exceed 1 MiB. Compressed SSE returns unsupported_sse_encoding.",
    "mock": "Recorded with a local mock server",
    "benchmark": "Apple M5, local mock with immediate replies. Model time excluded. The diagram illustrates the request path.",
    "offline": "Offline demo",
    "footer": "No external fonts, scripts or trackers.",
    "companion": "Bidirectional Chat ↔ Messages and stateless Responses bridges, SSE checks, safe 503 failover, tray controls and a LAN companion. Offline mode keeps the interface only.",
    "retry": "Backups are tried in order only on connection failure, timeout, HTTP 429/5xx or explicit quota exhaustion (402/422). Never after streaming starts or on an empty HTTP 200. A timeout can still mean the first server processed the request. After dispatch, POST failover requires --shared-idempotency and an Idempotency-Key shared across trusted targets.",
    "tests": "Local tests replay real client requests without a model or internet once dependencies are installed.",
    "language": "Language",
    "wizardTitle": "Set up Magpie-Rust",
    "tabDashboard": "Dashboard",
    "tabSetup": "Connect clients",
    "upstream": "Upstream",
    "tasks": "Task budgets",
    "desktopText": "Start and stop the same magpie-rust binary with Tauri 2, write settings as with magpie-rust init, copy client commands and edit budgets and the duplicate window. The dashboard polls GET /api/status every second for task budgets, connectivity, p50/p99 latency and recent requests. Blocked requests appear in red with reasons. The app follows the system theme and offers eight languages in the header.",
    "dockerText": "Compose binds only to host loopback (127.0.0.1:8787). Choose an upstream reachable from the container. Add authentication and TLS before exposing the gateway beyond localhost.",
    "focus": "Why a smaller scope than Magpie?",
    "scope": "Magpie-Rust forwards model names and /v1/models unchanged. It maintains no catalog that could drift, plugin marketplace, MCP Hub or automatic classifier. One API is enough by default. Override routes by protocol only when needed.",
    "wiring": "Desktop and the CLI use the same endpoint overrides. Close clients first. Connect backs up each file to .magpie-rust.bak and writes a .magpie-rust.json marker. Disconnect restores original bytes or removes a newly created file. If a file changed, reconcile edits manually. Doctor checks the port, TCP latency and client wiring. Use --home DIR for an isolated setup.",
    "live": "Two live Responses API calls returned OK. Direct and failover times below include provider latency. These are individual observations."
  },
  "zh-CN": {
    "skip": "跳到正文",
    "features": "功能",
    "install": "安装",
    "architecture": "架构",
    "privacy": "隐私与限制",
    "verified": "性能实测",
    "release": "发行版本",
    "headline": "专为 Claude Code、OpenAI Codex、OpenCode 打造的超轻 Rust 本地网关。",
    "copyInstall": "复制安装命令",
    "binary": "单文件",
    "startup": "冷启动",
    "idle": "空闲",
    "loaded": "压测后",
    "custom": "Codex 已有自定义上游",
    "download": "下载",
    "pain1": "额外维护的模型目录容易过期",
    "pain2": "手改配置容易丢失原设置",
    "pain3": "反复重试掩盖故障，还会消耗预算",
    "gain1": "原样转发模型 ID",
    "gain2": "自动备份，逐字节还原",
    "gain3": "显式故障转移记录与本地预算",
    "intro": "Magpie 轻量化单二进制 Rust 替代方案：OpenAI ↔ Anthropic 双向协议转换、按任务预算与防循环拦截、安全幂等 503 故障转移、可逆 .magpie-rust.bak 接线，以及桌面托盘 + 手机远程熔断。",
    "budget": "预算限制",
    "caps": "限制单次请求体字节数，按 X-Magpie-Task-Id 限制累计字节数和请求数。HTTP 400 的 error.message 指出需调整的参数，并附 reason、estimate 和 limit。",
    "duplicates": "重复拦截",
    "window": "时间窗口内，方法、路径、查询串、凭据、任务和请求体都相同的请求超过上限时，转发前即拦截（duplicate_request）。",
    "stream": "JSON 和 SSE 保留原始字节顺序。tool_calls 结束时缺少工具增量或上游断开，流以错误结束。流开始后不重试。",
    "health": "GET /healthz 返回 200 ok 表示网关在运行，不检测上游或凭据。",
    "artifacts": "安装包未签名，macOS Gatekeeper 和 Windows SmartScreen 可能会显示警告。",
    "source": "用稳定版 Rust 和 Cargo 从源码构建",
    "installer": "安装脚本用 .sha256 校验 v0.12.2 并安装到 ~/.local/bin。",
    "windows": "下载 ZIP 和 .sha256，用 Get-FileHash 校验。",
    "guide": "部署指南",
    "platforms": "支持平台",
    "flag": "参数",
    "env": "环境变量",
    "default": "默认值",
    "required": "必填",
    "disabled": "2,000 (0 表示关闭)",
    "keys": "只配置可信地址。每次尝试都会转发原始请求体和 Authorization 或 x-api-key。无遥测。",
    "logs": "stderr 的 JSON 日志（request、response_usage）不记录查询串、正文、提示词、模型文本、凭据和原始任务 ID。",
    "limits": "重启清空内存，最多 4096 个任务和 4096 个活跃摘要。无内置鉴权或负载均衡。",
    "usage": "预算只计算请求次数和请求体字节。输出字节和上游报告的 token 仅用于统计。估算用量不能作为账单或节省金额的依据。",
    "encoding": "用量解析只检查未压缩 JSON 的前 1 MiB。SSE 单事件上限 1 MiB，压缩流返回 unsupported_sse_encoding。",
    "mock": "本地模拟上游实录",
    "benchmark": "Apple M5，本地模拟上游即时响应，不含模型耗时。流程图仅作示意。",
    "offline": "离线演示",
    "footer": "不使用外部字体、外部脚本或跟踪器。",
    "companion": "双向 Chat ↔ Messages 与无状态 Responses 桥接、SSE 校验、503 安全切换、托盘控制和局域网手机端。离线仅保留界面。",
    "retry": "只在连接失败、超时、HTTP 429/5xx 或明确额度耗尽（402/422）时按序切换。流开始后或 HTTP 200 空回复绝不切换。超时不代表首个服务器没有处理请求。 POST 发出后，只有启用 --shared-idempotency 且可信上游共享 Idempotency-Key 去重时才能切换。",
    "tests": "依赖安装后，本地测试可离线回放真实客户端请求，无需模型。",
    "language": "语言",
    "wizardTitle": "设置 Magpie-Rust",
    "tabDashboard": "面板",
    "tabSetup": "接入客户端",
    "upstream": "上游",
    "tasks": "任务预算",
    "desktopText": "Tauri 2 桌面端可启停同一个 magpie-rust 程序，像 magpie-rust init 一样写配置、复制客户端命令并调整预算和重复窗口。面板每秒读取 GET /api/status，显示任务预算、上游连通性、p50/p99 延迟和最近请求。被拦截的请求标红并注明原因。主题跟随系统，顶栏可选八种语言。",
    "dockerText": "Compose 仅发布到宿主机回环地址（127.0.0.1:8787）。请指定容器内可达的上游。对外开放前需另加鉴权和 TLS。",
    "focus": "为什么比 Magpie 做得更少？",
    "scope": "Magpie-Rust 原样转发模型名和 /v1/models，不维护容易失步的目录，也不内置插件市场、MCP Hub 或自动分类器。默认只需一个 API，需要时再按协议分流。",
    "wiring": "桌面端和 CLI 共用接线逻辑。先关闭客户端。接入时逐文件备份到 .magpie-rust.bak，并写入 .magpie-rust.json 标记。断开时原样还原或删除本次新建的文件。若文件被另行修改，需先手动合并。doctor 检查端口、TCP 延迟和接入状态。用 --home DIR 隔离环境。",
    "live": "两次真实 Responses API 请求均返回 OK。以下直连与故障转移耗时包含上游延迟，仅为单次观察。"
  },
  "zh-TW": {
    "skip": "跳到正文",
    "features": "功能",
    "install": "安裝",
    "architecture": "架構",
    "privacy": "隱私與限制",
    "verified": "效能實測",
    "release": "發行版本",
    "headline": "專為 Claude Code、OpenAI Codex、OpenCode 打造的超輕 Rust 本機閘道。",
    "copyInstall": "複製安裝指令",
    "binary": "單檔",
    "startup": "冷啟動",
    "idle": "閒置",
    "loaded": "壓測後",
    "custom": "Codex 已有自訂供應商",
    "download": "下載",
    "pain1": "額外維護的模型目錄容易過期",
    "pain2": "手動修改可能遺失原設定",
    "pain3": "重試掩蓋故障，也消耗預算",
    "gain1": "原樣轉送模型 ID",
    "gain2": "自動備份，逐位元組還原",
    "gain3": "明確的容錯移轉紀錄與本機預算",
    "intro": "Magpie 輕量化單一執行檔 Rust 替代方案：OpenAI ↔ Anthropic 雙向協定轉換、依任務預算與防迴圈攔截、安全冪等 503 容錯移轉、可逆 .magpie-rust.bak 接線，以及系統匣 + 手機遠端熔斷。",
    "budget": "預算限制",
    "caps": "限制單次請求本文位元組數，按 X-Magpie-Task-Id 限制累計位元組數和請求數。HTTP 400 的 error.message 指出需調整的參數，並附 reason、estimate 和 limit。",
    "duplicates": "重複攔截",
    "window": "時間視窗內，方法、路徑、查詢串、認證資訊、任務和請求本文都相同的請求超過上限時，轉發前即攔截（duplicate_request）。",
    "stream": "JSON 和 SSE 保留原始位元組順序。tool_calls 結束時缺少工具增量或上游中斷連線，串流會以錯誤結束。串流開始後不重試。",
    "health": "GET /healthz 返回 200 ok 表示閘道在執行，不檢測上游或認證資訊。",
    "artifacts": "安裝檔未經簽署，macOS Gatekeeper 和 Windows SmartScreen 可能會顯示警告。",
    "source": "用穩定版 Rust 和 Cargo 從原始碼建置",
    "installer": "安裝腳本用 .sha256 驗證 v0.12.2 並安裝到 ~/.local/bin。",
    "windows": "下載 ZIP 和 .sha256，用 Get-FileHash 驗證。",
    "guide": "部署指南",
    "platforms": "支援平臺",
    "flag": "參數",
    "env": "環境變數",
    "default": "預設值",
    "required": "必填",
    "disabled": "2,000 (0 表示關閉)",
    "keys": "只設定可信任的網址。每次嘗試都會轉送原始請求本文及 Authorization 或 x-api-key。無遙測。",
    "logs": "stderr 的 JSON 日誌（request、response_usage）不記錄查詢串、正文、提示詞、模型文字、認證資訊和原始任務 ID。",
    "limits": "重新啟動會清空記憶體，最多 4096 個任務及 4096 個有效摘要。無內建驗證或負載平衡。",
    "usage": "預算只計算請求次數和請求本文位元組。輸出位元組和上游報告的 token 僅用於統計。估算用量不能作為帳單或節省金額的依據。",
    "encoding": "用量解析只檢查未壓縮 JSON 的前 1 MiB。SSE 單事件上限 1 MiB，壓縮流返回 unsupported_sse_encoding。",
    "mock": "本機模擬上游實錄",
    "benchmark": "Apple M5，本機模擬上游即時響應，不含模型耗時。流程圖僅作示意。",
    "offline": "離線演示",
    "footer": "不使用外部字型、外部腳本或跟蹤器。",
    "companion": "雙向 Chat ↔ Messages 與無狀態 Responses 橋接、SSE 檢查、503 安全切換、系統匣控制與區域網路手機端。離線僅保留介面。",
    "retry": "僅在連線失敗、逾時、HTTP 429/5xx 或明確指出額度用盡（402/422）時依序切換。串流開始後或 HTTP 200 空回應絕不切換。逾時時原伺服器仍可能已處理請求。 POST 送出後須啟用 --shared-idempotency，且可信上游共用 Idempotency-Key 去重才能切換。",
    "tests": "依賴安裝後，本地測試可離線回放真實用戶端請求，無需模型。",
    "language": "語言",
    "wizardTitle": "設定 Magpie-Rust",
    "tabDashboard": "儀表板",
    "tabSetup": "連接用戶端",
    "upstream": "上游",
    "tasks": "任務預算",
    "desktopText": "Tauri 2 桌面端可啟停同一個 magpie-rust 程式，像 magpie-rust init 一樣寫設定、複製用戶端命令並調整預算和重複偵測時間範圍。儀表板每秒讀取 GET /api/status，顯示任務預算、上游連通性、p50/p99 延遲和最近請求。被攔截的請求標紅並註明原因。主題跟隨系統，頂欄可選八種語言。",
    "dockerText": "Compose 僅釋出到主機回送位址（127.0.0.1:8787）。請指定容器內可達的上游。對外開放前需另加身分驗證和 TLS。",
    "focus": "為什麼比 Magpie 做得更少？",
    "scope": "Magpie-Rust 原樣轉送模型名稱和 /v1/models，不維護容易失去同步的目錄，也不內建外掛市集、MCP Hub 或自動分類器。預設只需一個 API，需要時再依協定分流。",
    "wiring": "桌面版與 CLI 共用連線設定。請先關閉用戶端。連接時將各檔案備份為 .magpie-rust.bak 並寫入 .magpie-rust.json 標記。中斷時會還原原始內容或刪除新建的檔案。若另有修改，請先手動合併。doctor 檢查連接埠、TCP 延遲與連線設定。可用 --home DIR 隔離環境。",
    "live": "兩次實際 Responses API 請求均回傳 OK。以下直連與容錯移轉耗時包含上游延遲，僅為個別觀察值。"
  },
  "ja": {
    "skip": "本文へ移動",
    "features": "機能",
    "install": "インストール",
    "architecture": "仕組み",
    "privacy": "プライバシーと制限",
    "verified": "実測結果",
    "release": "リリース",
    "headline": "Claude Code・OpenAI Codex・OpenCode 向けの超軽量ローカル Rust ゲートウェイ。",
    "copyInstall": "インストールコマンドをコピー",
    "binary": "バイナリ",
    "startup": "起動",
    "idle": "待機時",
    "loaded": "負荷試験後",
    "custom": "Codex のカスタムプロバイダー",
    "download": "ダウンロード",
    "pain1": "別のモデル一覧は古くなる",
    "pain2": "手作業で設定を失いやすい",
    "pain3": "再試行で障害が見えず費用が増える",
    "gain1": "元のモデル ID を転送",
    "gain2": "バイト単位でバックアップと復元",
    "gain3": "切替履歴とローカル上限",
    "intro": "Magpie の軽量シングルバイナリ Rust 代替：OpenAI ↔ Anthropic 双方向変換、タスク別上限・ループ遮断、安全な冪等 503 切替、可逆 .magpie-rust.bak 接続、トレイ＋スマホ遠隔遮断。",
    "budget": "利用上限",
    "caps": "本文のバイト数をリクエストごとに、合計バイト数と回数を X-Magpie-Task-Id ごとに制限します。HTTP 400 の error.message に変更すべき引数を示し、reason、estimate、limit を返します。",
    "duplicates": "重複の防止",
    "window": "メソッド、パス、クエリ、認証情報、タスク、本文が同じリクエストが一定期間内の上限を超えると、転送前に拒否します（duplicate_request）。",
    "stream": "JSON と SSE はバイト順を維持します。ツールの差分がないまま tool_calls で終了した場合や転送先との接続が切れた場合はエラーで終了し、配信開始後は再試行しません。",
    "health": "GET /healthz の 200 ok はゲートウェイの稼働のみを示し、転送先や認証情報は検証しません。",
    "artifacts": "インストーラーは未署名のため、macOS Gatekeeper や Windows SmartScreen で警告が表示される場合があります。",
    "source": "安定版 Rust と Cargo でソースからビルド",
    "installer": "v0.12.2を .sha256 で検証して ~/.local/bin にインストールします。",
    "windows": "ZIP と .sha256 をダウンロードし、Get-FileHash で検証します。",
    "guide": "デプロイ手順",
    "platforms": "対応環境",
    "flag": "オプション",
    "env": "環境変数",
    "default": "既定値",
    "required": "必須",
    "disabled": "2,000 (0 で無効)",
    "keys": "信頼できる転送先のみ指定してください。各転送先に元の本文と Authorization または x-api-key が送られます。テレメトリはありません。",
    "logs": "stderr の JSON ログ（request、response_usage）にクエリ、本文、プロンプト、モデル出力、認証情報、生のタスク ID は残しません。",
    "limits": "再起動でリセットされ、最大 4096 タスクと 4096 件のダイジェストを保持します。組み込み認証と負荷分散はありません。",
    "usage": "上限はリクエスト数と本文のバイト数で判定します。出力バイト数と報告されたトークン数は統計専用です。推定値は請求額や削減額を示すものではありません。",
    "encoding": "使用量の解析対象は非圧縮 JSON の先頭 1 MiB までです。SSE は各イベント最大 1 MiB で、圧縮時は unsupported_sse_encoding を返します。",
    "mock": "ローカルのモックサーバーで記録",
    "benchmark": "Apple M5 で即時応答するローカルモックを使用。モデル処理時間は含みません。図は処理の概略です。",
    "offline": "オフラインデモ",
    "footer": "外部フォント、外部スクリプト、トラッカーは使用していません。",
    "companion": "双方向 Chat ↔ Messages とステートレス Responses 変換、SSE 検証、503 安全切替、トレイ操作、LAN モバイル画面。オフラインでは画面のみ利用可能です。",
    "retry": "接続失敗、タイムアウト、HTTP 429/5xx、明示的な枠の超過（402/422）の場合のみ順に切り替えます。配信開始後や空の HTTP 200 では切り替えません。タイムアウト時も元のサーバーで処理済みの可能性があります。 POST 送信後の切替には --shared-idempotency と信頼済み接続先で共有する Idempotency-Key が必要です。",
    "tests": "依存関係の導入後はモデルやネット接続なしで実際のクライアントのリクエストを再生できます。",
    "language": "言語",
    "wizardTitle": "Magpie-Rust の初期設定",
    "tabDashboard": "ダッシュボード",
    "tabSetup": "クライアント接続",
    "upstream": "転送先",
    "tasks": "タスク別の上限",
    "desktopText": "Tauri 2 から同じ magpie-rust を起動・停止し、magpie-rust init と同じ設定を書き込めます。接続コマンドのコピーや上限と重複判定期間の変更も可能です。毎秒 GET /api/status でタスク別の利用状況、接続状態、p50/p99 レイテンシ、最近のリクエストを取得し、拒否したものは理由付きで赤く表示します。テーマは OS に連動し、上部で 8 言語を選べます。",
    "dockerText": "Compose はホストのループバック（127.0.0.1:8787）にのみ公開します。コンテナから届く転送先を指定し、外部公開前に認証と TLS を追加してください。",
    "focus": "Magpie よりも機能を絞った理由",
    "scope": "モデル名と /v1/models を変更せず転送します。同期ずれを招く独自カタログ、プラグイン市場、MCP Hub、自動分類器はありません。通常は API 1 つで十分で、必要な場合だけプロトコル別に設定できます。",
    "wiring": "デスクトップと CLI は同じ接続設定を使います。クライアントを終了してから接続すると、各ファイルに .magpie-rust.bak と .magpie-rust.json が付きます。解除すると元のバイト列を復元し、新規ファイルは削除します。変更があれば手動で統合してください。doctor はポート、TCP 遅延と接続設定を確認します。隔離には --home DIR を使います。",
    "live": "実際の Responses API 呼び出し 2 回で OK を確認しました。直接転送と切り替え時の値は転送先の遅延を含む単発の観測です。"
  },
  "ko": {
    "skip": "본문으로 이동",
    "features": "기능",
    "install": "설치",
    "architecture": "아키텍처",
    "privacy": "개인정보 보호 및 제한",
    "verified": "성능 측정",
    "release": "릴리스",
    "headline": "Claude Code·OpenAI Codex·OpenCode 전용 초경량 로컬 Rust 게이트웨이.",
    "copyInstall": "설치 명령 복사",
    "binary": "바이너리",
    "startup": "시작",
    "idle": "유휴",
    "loaded": "부하 후",
    "custom": "Codex 사용자 지정 공급자",
    "download": "다운로드",
    "pain1": "별도 목록은 금방 낡습니다",
    "pain2": "직접 편집하면 설정이 사라지기 쉽습니다",
    "pain3": "재시도가 장애를 가리고 비용을 늘립니다",
    "gain1": "원래 모델 ID 전달",
    "gain2": "바이트 단위 백업 및 복원",
    "gain3": "장애 조치 기록과 로컬 한도",
    "intro": "Magpie의 경량 단일 바이너리 Rust 대안: OpenAI ↔ Anthropic 양방향 변환, 작업별 예산·루프 차단, 안전한 멱등 503 장애 조치, 복원 가능한 .magpie-rust.bak 연결, 트레이 + 모바일 원격 차단기.",
    "budget": "사용 한도",
    "caps": "요청별 본문 크기와 X-Magpie-Task-Id별 총 바이트 및 요청 수를 제한합니다. HTTP 400의 error.message에 조정할 옵션을 표시하고 reason, estimate, limit을 반환합니다.",
    "duplicates": "중복 차단",
    "window": "일정 시간 안에 메서드, 경로, 쿼리, 인증 정보, 작업, 본문이 같은 요청이 한도를 넘으면 전달 전에 차단합니다(duplicate_request).",
    "stream": "JSON과 SSE의 바이트 순서를 유지합니다. 도구 호출 증분 없이 tool_calls로 끝나거나 업스트림 연결이 끊기면 스트림을 오류로 종료합니다. 스트리밍 시작 후에는 재시도하지 않습니다.",
    "health": "GET /healthz의 200 ok는 게이트웨이 실행 상태만 나타냅니다. 업스트림과 인증 정보는 검사하지 않습니다.",
    "artifacts": "설치 파일에 서명이 없어 macOS Gatekeeper와 Windows SmartScreen에서 경고가 표시될 수 있습니다.",
    "source": "안정 버전 Rust와 Cargo로 소스 빌드",
    "installer": "v0.12.2을 .sha256으로 검증하고 ~/.local/bin에 설치합니다.",
    "windows": "ZIP과 .sha256을 내려받아 Get-FileHash로 검증하세요.",
    "guide": "배포 안내",
    "platforms": "지원 플랫폼",
    "flag": "옵션",
    "env": "환경 변수",
    "default": "기본값",
    "required": "필수",
    "disabled": "2,000 (0이면 해제)",
    "keys": "신뢰하는 서버만 지정하세요. 시도하는 각 서버에 원래 본문과 Authorization 또는 x-api-key가 전달됩니다. 원격 측정은 없습니다.",
    "logs": "stderr JSON 로그(request, response_usage)에 쿼리, 본문, 프롬프트, 모델 텍스트, 인증 정보, 원본 작업 ID를 남기지 않습니다.",
    "limits": "재시작하면 초기화됩니다. 작업과 활성 해시를 각각 최대 4096개 보관합니다. 자체 인증이나 부하 분산은 없습니다.",
    "usage": "한도는 요청 수와 본문 바이트로 계산합니다. 출력 바이트와 보고된 토큰은 통계에만 사용합니다. 추정치는 청구액이나 절감액을 뜻하지 않습니다.",
    "encoding": "사용량 분석은 압축하지 않은 JSON의 첫 1 MiB까지만 수행합니다. SSE 이벤트는 최대 1 MiB이며 압축 시 unsupported_sse_encoding을 반환합니다.",
    "mock": "로컬 모의 서버에서 기록",
    "benchmark": "Apple M5에서 즉시 응답하는 로컬 모의 서버로 측정했습니다. 모델 처리 시간은 제외했습니다. 그림은 요청 흐름을 설명합니다.",
    "offline": "오프라인 데모",
    "footer": "외부 글꼴, 외부 스크립트, 추적기를 사용하지 않습니다.",
    "companion": "양방향 Chat ↔ Messages 및 무상태 Responses 브리지, SSE 검증, 503 안전 전환, 트레이 제어, LAN 모바일 화면. 오프라인에서는 화면만 유지됩니다.",
    "retry": "연결 실패, 시간 초과, HTTP 429/5xx 또는 명시적 할당량 소진(402/422)에만 순서대로 전환합니다. 스트림 시작 후나 빈 HTTP 200에는 전환하지 않습니다. 시간 초과 시에도 원래 서버에서 처리했을 수 있습니다. POST 전송 후 전환하려면 --shared-idempotency 및 신뢰하는 서버 간 Idempotency-Key 중복 제거가 필요합니다.",
    "tests": "의존성을 설치하면 인터넷이나 모델 없이 실제 클라이언트 요청을 재생해 테스트합니다.",
    "language": "언어",
    "wizardTitle": "Magpie-Rust 초기 설정",
    "tabDashboard": "대시보드",
    "tabSetup": "클라이언트 연결",
    "upstream": "업스트림",
    "tasks": "작업별 한도",
    "desktopText": "Tauri 2에서 같은 magpie-rust 실행 파일을 시작하거나 중지하고 magpie-rust init과 같은 설정을 저장합니다. 연결 명령을 복사하고 한도와 중복 감지 기간을 조정할 수 있습니다. 대시보드는 매초 GET /api/status로 작업별 한도, 연결 상태, p50/p99 지연 시간과 최근 요청을 확인합니다. 차단된 요청은 사유와 함께 빨간색으로 표시합니다. 시스템 테마를 따르며 상단에서 8개 언어를 선택할 수 있습니다.",
    "dockerText": "Compose는 호스트 루프백(127.0.0.1:8787)에만 포트를 엽니다. 컨테이너에서 연결 가능한 업스트림을 지정하세요. 외부 공개 전에는 인증과 TLS를 추가하세요.",
    "focus": "Magpie보다 범위를 좁힌 이유",
    "scope": "모델 이름과 /v1/models를 그대로 전달합니다. 동기화 문제가 생길 수 있는 별도 카탈로그, 플러그인 마켓, MCP Hub, 자동 분류기는 없습니다. 기본 API 하나로 시작하고 필요할 때만 프로토콜별로 분리하세요.",
    "wiring": "데스크톱과 CLI가 같은 연결 설정을 사용합니다. 클라이언트를 닫고 연결하면 각 파일에 .magpie-rust.bak 백업과 .magpie-rust.json 표시를 만듭니다. 해제 시 원본을 복원하거나 새 파일을 삭제합니다. 추가 변경은 직접 병합하세요. doctor로 포트, TCP 지연 시간과 연결 설정을 확인합니다. --home DIR로 격리할 수 있습니다.",
    "live": "실제 Responses API 요청 두 건 모두 OK를 반환했습니다. 직접 연결 및 장애 조치 시간은 서버 지연을 포함한 개별 관측값입니다."
  },
  "es": {
    "skip": "Ir al contenido",
    "features": "Funciones",
    "install": "Instalar",
    "architecture": "Arquitectura",
    "privacy": "Privacidad y límites",
    "verified": "Rendimiento",
    "release": "Versiones",
    "headline": "Pasarela local ultraligera en Rust para Claude Code, OpenAI Codex y OpenCode.",
    "copyInstall": "Copiar comando de instalación",
    "binary": "Binario",
    "startup": "Inicio",
    "idle": "en reposo",
    "loaded": "tras la carga",
    "custom": "Proveedor personalizado de Codex",
    "download": "Descargar",
    "pain1": "Un catálogo duplicado se desfasa",
    "pain2": "Los cambios manuales pueden perderse",
    "pain3": "Los reintentos ocultan fallos y aumentan el gasto",
    "gain1": "ID de modelo original",
    "gain2": "Copia y restauración byte a byte",
    "gain3": "Registro de conmutación y límites locales",
    "intro": "Alternativa ligera en binario único Rust a Magpie: puentes bidireccionales OpenAI ↔ Anthropic, presupuestos por tarea, bloqueo anti-bucles, conmutación 503 idempotente, cableado .magpie-rust.bak reversible y pausa remota desde el móvil.",
    "budget": "Límites de uso",
    "caps": "Limita los bytes del cuerpo por solicitud y el total de bytes y solicitudes por X-Magpie-Task-Id. La respuesta HTTP 400 indica en error.message qué opción ajustar e incluye reason, estimate y limit.",
    "duplicates": "Bloqueo de duplicados",
    "window": "Si se supera el límite del intervalo, se bloquean antes del envío las solicitudes con el mismo método, ruta, consulta, credenciales, tarea y cuerpo (duplicate_request).",
    "stream": "JSON y SSE conservan el orden de los bytes. Si tool_calls termina sin datos incrementales de herramientas o se corta la conexión, el flujo termina con un error. No se reintenta un flujo iniciado.",
    "health": "GET /healthz devuelve 200 ok si la pasarela funciona. No comprueba el servidor de destino ni las credenciales.",
    "artifacts": "Los instaladores no están firmados. macOS Gatekeeper y Windows SmartScreen pueden mostrar advertencias.",
    "source": "Compilar con Rust estable y Cargo",
    "installer": "El instalador verifica v0.12.2 con .sha256 y la instala en ~/.local/bin.",
    "windows": "Descarga el ZIP y .sha256 y verifica con Get-FileHash.",
    "guide": "Despliegue",
    "platforms": "Plataformas compatibles",
    "flag": "Opción",
    "env": "Variable de entorno",
    "default": "Valor predeterminado",
    "required": "obligatoria",
    "disabled": "2,000 (0 desactiva)",
    "keys": "Usa solo destinos de confianza. Cada servidor al que se intenta conectar recibe el cuerpo original y Authorization o x-api-key. Sin telemetría.",
    "logs": "Los registros JSON de stderr (request, response_usage) omiten consultas, cuerpos, instrucciones, texto del modelo, credenciales e identificadores originales de tarea.",
    "limits": "La memoria se borra al reiniciar. Máximo de 4096 tareas y 4096 resúmenes activos. Sin autenticación integrada ni balanceo.",
    "usage": "Los límites cuentan solicitudes y bytes del cuerpo. Los bytes de salida y los tokens declarados solo sirven para estadísticas. Las estimaciones no indican importes facturados ni ahorros.",
    "encoding": "Se analiza hasta 1 MiB de JSON sin comprimir para medir el uso. Cada evento SSE admite hasta 1 MiB. El SSE comprimido devuelve unsupported_sse_encoding.",
    "mock": "Grabado con un servidor simulado local",
    "benchmark": "Apple M5 con respuesta simulada local inmediata. Se excluye el tiempo del modelo. El diagrama es ilustrativo.",
    "offline": "Demostración sin conexión",
    "footer": "Sin fuentes externas, scripts de terceros ni rastreadores.",
    "companion": "Puentes bidireccionales Chat ↔ Messages y Responses sin estado, verificación SSE, conmutación 503 segura, bandeja y panel móvil en LAN. Solo la interfaz funciona sin conexión.",
    "retry": "Solo se cambia en orden por fallo de conexión, tiempo agotado, HTTP 429/5xx o cuota agotada explícita (402/422). Nunca tras iniciar el flujo ni con un HTTP 200 vacío. Un servidor puede haber procesado la solicitud aunque expire el plazo. Tras enviar un POST se requiere --shared-idempotency y deduplicación por Idempotency-Key entre destinos de confianza.",
    "tests": "Una vez instaladas las dependencias, las pruebas locales reproducen solicitudes reales sin modelo ni conexión a internet.",
    "language": "Idioma",
    "wizardTitle": "Configurar Magpie-Rust",
    "tabDashboard": "Panel",
    "tabSetup": "Conectar clientes",
    "upstream": "Servidor de destino",
    "tasks": "Límites por tarea",
    "desktopText": "La aplicación Tauri 2 inicia y detiene el mismo binario magpie-rust, configura como magpie-rust init, permite copiar comandos y ajustar límites e intervalos de detección. Cada segundo, el panel consulta GET /api/status para mostrar cuotas, conectividad, latencia p50/p99 y solicitudes recientes. Las bloqueadas aparecen en rojo con el motivo. Sigue el tema del sistema y ofrece ocho idiomas en la barra superior.",
    "dockerText": "Compose solo publica en la interfaz local del host (127.0.0.1:8787). Elige un destino accesible desde el contenedor. Añade autenticación y TLS antes de exponer la pasarela al exterior.",
    "focus": "Por qué un alcance menor que Magpie",
    "scope": "Magpie-Rust transmite sin cambios los nombres de modelos y /v1/models. Prescinde de un catálogo que pueda quedar desfasado, mercado de complementos, MCP Hub y clasificación automática. Basta una API salvo que prefieras separar protocolos.",
    "wiring": "La aplicación y la CLI comparten la configuración. Cierra los clientes antes de conectar. Se crean una copia .magpie-rust.bak y una marca .magpie-rust.json por archivo. Al desconectar se restaura el original exacto o se elimina el archivo nuevo. Integra a mano los cambios posteriores. doctor comprueba el puerto, la latencia TCP y los clientes. Usa --home DIR para aislar la prueba.",
    "live": "Dos llamadas reales a Responses API devolvieron OK. Los tiempos directo y con respaldo incluyen la latencia del proveedor y son observaciones individuales."
  },
  "de": {
    "skip": "Zum Inhalt",
    "features": "Funktionen",
    "install": "Installation",
    "architecture": "Architektur",
    "privacy": "Datenschutz und Grenzen",
    "verified": "Messwerte",
    "release": "Versionen",
    "headline": "Ultraleichtes lokales Rust-Gateway für Claude Code, OpenAI Codex & OpenCode.",
    "copyInstall": "Installationsbefehl kopieren",
    "binary": "Dateigröße",
    "startup": "Start",
    "idle": "im Leerlauf",
    "loaded": "nach Last",
    "custom": "Eigener Codex-Anbieter",
    "download": "Herunterladen",
    "pain1": "Ein zweiter Modellkatalog veraltet",
    "pain2": "Manuelle Änderungen gehen leicht verloren",
    "pain3": "Wiederholungen verdecken Ausfälle und kosten Geld",
    "gain1": "Originale Modell-ID weiterleiten",
    "gain2": "Bytegenau sichern und wiederherstellen",
    "gain3": "Protokollierte Ausweichrouten und lokale Limits",
    "intro": "Schlanke Einzelbinary-Alternative in Rust zu Magpie: bidirektionale OpenAI ↔ Anthropic-Übersetzung, Aufgaben-Budgets, Schleifenschutz, sicheres idempotentes 503-Failover, reversible .magpie-rust.bak-Anbindung und mobiler Not-Aus.",
    "budget": "Budgets",
    "caps": "Begrenzt die Größe des Anfragekörpers sowie Gesamtbytes und Anfragen pro X-Magpie-Task-Id. HTTP 400 nennt in error.message die anzupassende Option und liefert reason, estimate und limit.",
    "duplicates": "Duplikaterkennung",
    "window": "Stimmen Methode, Pfad, Abfrage, Zugangsdaten, Aufgabe und Inhalt überein, blockiert Magpie-Rust weitere Anfragen über dem Limit im Zeitfenster vor der Weiterleitung (duplicate_request).",
    "stream": "Die Bytereihenfolge bleibt bei JSON und SSE erhalten. Ein Abschluss mit tool_calls ohne Tool-Deltas oder ein Verbindungsabbruch beendet den Stream mit einem Fehler. Laufende Streams werden nie erneut gestartet.",
    "health": "GET /healthz meldet 200 ok, wenn das Gateway läuft. Zielserver und Zugangsdaten werden nicht geprüft.",
    "artifacts": "Die Installationspakete sind nicht signiert. macOS Gatekeeper und Windows SmartScreen können Warnungen anzeigen.",
    "source": "Mit stabilem Rust und Cargo aus dem Quellcode bauen",
    "installer": "Das Skript prüft v0.12.2 anhand von .sha256 und installiert sie in ~/.local/bin.",
    "windows": "Lade ZIP und .sha256 herunter und prüfe die Datei mit Get-FileHash.",
    "guide": "Bereitstellung",
    "platforms": "Unterstützte Plattformen",
    "flag": "Option",
    "env": "Umgebungsvariable",
    "default": "Standardwert",
    "required": "erforderlich",
    "disabled": "2,000 (0 deaktiviert)",
    "keys": "Nur vertrauenswürdige Ziele eintragen. Jeder angefragte Server erhält den ursprünglichen Inhalt und Authorization oder x-api-key. Keine Telemetrie.",
    "logs": "Die JSON-Protokolle auf stderr (request, response_usage) enthalten weder Abfrageparameter, Inhalte, Prompts oder Modelltext noch Zugangsdaten oder ursprüngliche Aufgaben-IDs.",
    "limits": "Beim Neustart wird der Speicher geleert. Maximal 4096 Aufgaben und 4096 aktive Hashwerte. Keine integrierte Authentifizierung oder Lastverteilung.",
    "usage": "Budgets zählen Anfragen und Bytes des Anfragekörpers. Ausgabebytes und gemeldete Tokens dienen nur der Statistik. Schätzwerte geben weder Kosten noch Einsparungen an.",
    "encoding": "Die Nutzungsanalyse liest bis zu 1 MiB unkomprimiertes JSON. SSE-Ereignisse dürfen höchstens 1 MiB groß sein. Komprimiertes SSE führt zu unsupported_sse_encoding.",
    "mock": "Mit lokalem Testserver aufgezeichnet",
    "benchmark": "Apple M5 mit sofort antwortendem lokalem Testserver, ohne Modelllaufzeit. Die Grafik zeigt den Ablauf schematisch.",
    "offline": "Offline-Demo",
    "footer": "Keine externen Schriftarten, externen Skripte oder Tracker.",
    "companion": "Bidirektionales Chat ↔ Messages & zustandsloses Responses-Bridge, SSE-Prüfung, sicheres 503-Failover, Tray-Steuerung und mobile LAN-Ansicht. Offline bleibt nur die Oberfläche verfügbar.",
    "retry": "Wechsel in Reihenfolge nur bei Verbindungsfehler, Zeitüberschreitung, HTTP 429/5xx oder ausdrücklich erschöpftem Kontingent (402/422). Kein Wechsel bei leerem HTTP 200 oder nach Streambeginn. Trotz Zeitüberschreitung kann die erste Anfrage verarbeitet worden sein. Nach dem POST-Versand erfordert der Wechsel --shared-idempotency und gemeinsame Deduplizierung per Idempotency-Key bei vertrauenswürdigen Zielen.",
    "tests": "Nach Installation der Abhängigkeiten spielen lokale Tests echte Clientanfragen ohne Modell und Internetzugang nach.",
    "language": "Sprache",
    "wizardTitle": "Magpie-Rust einrichten",
    "tabDashboard": "Übersicht",
    "tabSetup": "Clients verbinden",
    "upstream": "Zielserver",
    "tasks": "Aufgabenbudgets",
    "desktopText": "Die Tauri-2-App startet und stoppt dieselbe magpie-rust-Binärdatei und schreibt die Konfiguration wie magpie-rust init. Du kannst Clientbefehle kopieren, Budgets und Zeitfenster ändern. Die Übersicht ruft jede Sekunde über GET /api/status Aufgabenbudgets, Erreichbarkeit, p50/p99-Latenz und letzte Anfragen ab. Blockierte Anfragen erscheinen rot mit Begründung. Das Design folgt dem System, die Kopfzeile bietet acht Sprachen.",
    "dockerText": "Compose bindet nur an die Loopback-Adresse des Hosts (127.0.0.1:8787). Wähle ein vom Container erreichbares Ziel. Richte vor externem Zugriff Authentifizierung und TLS ein.",
    "focus": "Warum weniger Funktionen als bei Magpie?",
    "scope": "Magpie-Rust reicht Modellnamen und /v1/models unverändert durch. Ein eigener, potenziell veralteter Katalog, Plugin-Marktplatz, MCP Hub und automatische Klassifizierung entfallen. Eine API genügt, bei Bedarf lassen sich Protokolle trennen.",
    "wiring": "Desktop und CLI verwenden dieselbe Einrichtung. Schließe zuerst die Clients. Pro Datei entstehen eine Sicherung .magpie-rust.bak und eine Markierung .magpie-rust.json. Beim Trennen wird das Original bytegenau wiederhergestellt oder die neue Datei entfernt. Spätere Änderungen musst du manuell zusammenführen. doctor prüft Port, TCP-Latenz und Clientkonfiguration. --home DIR isoliert den Test.",
    "live": "Zwei echte Responses-API-Aufrufe ergaben OK. Die Einzelmessungen für direkte Weiterleitung und Ausweichziel enthalten die Anbieterzeit."
  },
  "fr": {
    "skip": "Aller au contenu",
    "features": "Fonctionnalités",
    "install": "Installation",
    "architecture": "Architecture",
    "privacy": "Confidentialité et limites",
    "verified": "Performances",
    "release": "Versions",
    "headline": "Passerelle locale ultralégère en Rust pour Claude Code, OpenAI Codex et OpenCode.",
    "copyInstall": "Copier la commande d’installation",
    "binary": "Binaire",
    "startup": "Démarrage",
    "idle": "au repos",
    "loaded": "après charge",
    "custom": "Fournisseur Codex personnalisé",
    "download": "Télécharger",
    "pain1": "Un second catalogue devient obsolète",
    "pain2": "Les modifications manuelles se perdent",
    "pain3": "Les nouvelles tentatives masquent les pannes et coûtent cher",
    "gain1": "Identifiant du modèle inchangé",
    "gain2": "Sauvegarde et restauration à l’octet près",
    "gain3": "Historique des bascules et limites locales",
    "intro": "Alternative légère en binaire unique Rust à Magpie : traduction bidirectionnelle OpenAI ↔ Anthropic, quotas par tâche, anti-boucles, bascule 503 idempotente, câblage réversible .magpie-rust.bak et coupe-circuit mobile.",
    "budget": "Quotas",
    "caps": "Limite la taille du corps par requête et le cumul des octets et des requêtes par X-Magpie-Task-Id. La réponse HTTP 400 indique dans error.message l’option à modifier et fournit reason, estimate et limit.",
    "duplicates": "Blocage des doublons",
    "window": "Au-delà du seuil dans la fenêtre prévue, les requêtes de méthode, chemin, paramètres, identifiants, tâche et corps identiques sont bloquées avant transmission (duplicate_request).",
    "stream": "L’ordre des octets JSON et SSE est préservé. Une fin tool_calls sans fragment d’appel d’outil ou une déconnexion du serveur interrompt le flux avec une erreur. Un flux commencé n’est jamais relancé.",
    "health": "GET /healthz renvoie 200 ok si la passerelle fonctionne, sans vérifier le serveur cible ni les identifiants.",
    "artifacts": "Les programmes d’installation ne sont pas signés. macOS Gatekeeper et Windows SmartScreen peuvent afficher un avertissement.",
    "source": "Compiler avec Rust stable et Cargo",
    "installer": "Le script vérifie v0.12.2 avec .sha256 et l’installe dans ~/.local/bin.",
    "windows": "Téléchargez le ZIP et le fichier .sha256 puis vérifiez avec Get-FileHash.",
    "guide": "Déploiement",
    "platforms": "Plateformes prises en charge",
    "flag": "Option",
    "env": "Variable d’environnement",
    "default": "Valeur par défaut",
    "required": "obligatoire",
    "disabled": "2,000 (0 pour désactiver)",
    "keys": "Utilisez uniquement des cibles de confiance. Chaque serveur sollicité reçoit le corps initial et Authorization ou x-api-key. Aucune télémétrie.",
    "logs": "Les journaux JSON sur stderr (request, response_usage) excluent paramètres de requête, corps, invites, texte du modèle, identifiants d’accès et ID de tâche bruts.",
    "limits": "La mémoire est vidée au redémarrage. Maximum de 4096 tâches et 4096 empreintes actives. Aucune authentification intégrée ni répartition de charge.",
    "usage": "Les quotas portent sur le nombre de requêtes et les octets du corps. Octets de sortie et jetons déclarés servent aux statistiques. Les estimations ne chiffrent ni facture ni économies.",
    "encoding": "L’analyse de l’usage lit au plus 1 MiB de JSON non compressé. Chaque événement SSE est limité à 1 MiB. Un flux compressé entraîne unsupported_sse_encoding.",
    "mock": "Enregistré avec un serveur simulé local",
    "benchmark": "Apple M5 avec réponse locale simulée immédiate, hors temps de traitement du modèle. Le schéma est illustratif.",
    "offline": "Démo hors ligne",
    "footer": "Aucune police externe, aucun script tiers ni traceur.",
    "companion": "Passerelles bidirectionnelles Chat ↔ Messages et Responses sans état, contrôle SSE, bascule 503 sécurisée, zone de notification et vue mobile sur LAN. Seule l’interface reste disponible hors ligne.",
    "retry": "Basculement dans l’ordre uniquement en cas d’échec de connexion, délai dépassé, HTTP 429/5xx ou quota explicitement épuisé (402/422). Jamais après le début du flux ni sur un HTTP 200 vide. Le premier serveur peut avoir traité la requête malgré le délai dépassé. Après envoi du POST, le basculement exige --shared-idempotency et une déduplication commune par Idempotency-Key entre serveurs de confiance.",
    "tests": "Après installation des dépendances, les tests locaux rejouent de vraies requêtes clientes sans modèle ni accès Internet.",
    "language": "Langue",
    "wizardTitle": "Configurer Magpie-Rust",
    "tabDashboard": "Tableau de bord",
    "tabSetup": "Connecter les clients",
    "upstream": "Serveur cible",
    "tasks": "Quotas par tâche",
    "desktopText": "L’application Tauri 2 démarre et arrête le même binaire magpie-rust et écrit la configuration comme magpie-rust init. Copiez les commandes de connexion et ajustez les quotas et la fenêtre de détection. Chaque seconde, le tableau de bord interroge GET /api/status pour afficher les quotas, la connectivité, la latence p50/p99 et les dernières requêtes. Les refus apparaissent en rouge avec leur motif. Le thème suit le système et le bandeau propose huit langues.",
    "dockerText": "Compose publie uniquement sur la boucle locale de l’hôte (127.0.0.1:8787). Choisissez une cible accessible depuis le conteneur. Ajoutez une authentification et TLS avant toute exposition externe.",
    "focus": "Pourquoi un périmètre plus restreint que Magpie ?",
    "scope": "Magpie-Rust transmet les noms de modèles et /v1/models tels quels. Aucun catalogue à synchroniser, marché d’extensions, MCP Hub ou classement automatique. Une API suffit, avec séparation par protocole si nécessaire.",
    "wiring": "L’application et la CLI partagent la même configuration. Fermez les clients. La connexion crée une sauvegarde .magpie-rust.bak et un marqueur .magpie-rust.json par fichier. La déconnexion restaure l’original exact ou supprime le nouveau fichier. Fusionnez manuellement les modifications ultérieures. doctor vérifie le port, la latence TCP et les clients. Utilisez --home DIR pour isoler le test.",
    "live": "Deux appels réels à la Responses API ont renvoyé OK. Les durées en direct et avec basculement incluent la latence du fournisseur et restent des mesures ponctuelles."
  }
};

const onboardingStrings = {
  "en": {
    "navStart": "Get started",
    "navDemo": "Demo",
    "tabPhone": "Phone · Pair",
    "tabDesktop": "Desktop · Install",
    "phoneTitle": "Pair with your installed gateway",
    "phoneSub": "Keep the gateway on 127.0.0.1. Pair this phone over your trusted local network with three real prerequisites.",
    "phoneBadge": "PWA · LAN HTTPS",
    "phoneStep1Title": "Trusted HTTPS on LAN",
    "phoneStep1Body": "Run companion.py on the same computer over HTTPS (:9443) with a certificate trusted by this phone and your private LAN IP in its SAN.",
    "phoneStep2Title": "One-time link or QR",
    "phoneStep2Body": "Scan the terminal QR within 120 seconds (or paste the HTTPS link once). No provider key is inside; it creates one 24-hour HttpOnly session.",
    "phoneStep3Title": "Optional controls",
    "phoneStep3Body": "Read-only by default. To pause or resume from your phone, start both the gateway and companion with the same --control-dir.",
    "troubleTitle": "Pairing or control failed? Pick what you see:",
    "troubleExpiredBtn": "QR expired / Pair again",
    "troubleCertBtn": "HTTPS / Certificate blocked",
    "troubleControlBtn": "No Pause / Unconfirmed",
    "troubleExpiredHead": "One-time link expired or already used",
    "troubleExpiredBody": "Each QR fragment works once within 120 seconds. Restart companion.py on the computer to print a fresh QR, and avoid opening the link in a second browser first.",
    "troubleCertHead": "Certificate untrusted or LAN IP mismatch",
    "troubleCertBody": "The phone must trust the CA that signed the cert, and the cert SAN must include the computer’s private IPv4 address (RFC 1918). Verify you are on the same LAN and retry.",
    "troubleControlHead": "Read-only mode or gate file unconfirmed",
    "troubleControlBody": "Pause/Resume stay hidden unless both magpie-rust serve and companion.py use the same --control-dir. If Control unconfirmed (503) appears, stop companion.py, reset magpie-rust.gate to \"active 0\", and restart.",
    "noPcTitle": "No computer with Magpie-Rust yet?",
    "noPcBody": "Try the safe Pause & Resume demo below right now, or copy the desktop release link to open on macOS, Windows or Linux.",
    "tryDemoCta": "Try Pause & Resume demo",
    "copyReleaseLink": "Copy desktop link",
    "copiedLink": "✓ Link copied",
    "seeDesktopSteps": "See desktop steps",
    "androidTestBadge": "Android APK · Release-signed",
    "androidTestNote": "Offline release-signed APK (not a Play Store listing). Verify its .sha256 and pinned certificate fingerprint before sideloading, or use the LAN PWA.",
    "androidTestLink": "Download Android APK ↗",
    "desktopStartTitle": "Install for your system, then confirm it is running",
    "desktopStartSub": "Pick your OS to download Magpie-Rust Desktop v0.12.2 or use the CLI. Verify the gateway locally before connecting clients.",
    "osDownloadMac": "Download for macOS arm64 (.dmg)",
    "osDownloadWin": "Download for Windows x64 (.msi)",
    "osDownloadLinux": "Download for Linux x64 (.AppImage)",
    "osMetaMac": "Unsigned v0.12.2 installer · Verify SHA256SUMS.txt · CLI also available via install.sh.",
    "osMetaWin": "Unsigned v0.12.2 installer (.exe and CLI .zip also on Releases) · Verify with Get-FileHash.",
    "osMetaLinux": "Unsigned v0.12.2 AppImage (.deb and CLI .tar.gz also on Releases) · Verify SHA256SUMS.txt.",
    "osDetected": "Recommended for your OS",
    "verifyStep1Title": "Desktop window & tray",
    "verifyStep1Body": "After opening Magpie-Rust Desktop, confirm the top badge shows Running on 127.0.0.1:8787. Closing the window keeps the tray menu active.",
    "verifyStep2Title": "Check /healthz",
    "verifyStep2Body": "Run curl http://127.0.0.1:8787/healthz — 200 ok confirms the local gateway is listening (it does not call your upstream).",
    "verifyStep3Title": "Run magpie-rust doctor",
    "verifyStep3Body": "Verify port reachability, TCP latency and Claude Code, Codex or OpenCode wiring before starting agent tasks.",
    "demoTitle": "See Pause & Resume in action",
    "demoBadge": "INTERACTIVE DEMO · SIMULATED ONLY · NO LOCAL CONNECTION",
    "demoLead": "Try Magpie-Rust’s actual Companion control surface below. All state is simulated inside this page — it never connects to your computer or sends network requests.",
    "demoTag": "DEMO",
    "simLabel": "GATEWAY · LAN (SIMULATED)",
    "simRoute": "Last upstream",
    "simGate": "Gate file",
    "simRecent": "Recent requests",
    "simBlocked": "Paused blocks",
    "demoPause": "Pause",
    "demoResume": "Resume",
    "demoSend": "Send sample request",
    "demoSimError": "Simulate control error",
    "demoRecover": "Reset gate to active 0",
    "simLogTitle": "Simulated gateway result",
    "simLogBadge": "127.0.0.1:8787 (mock)",
    "simFootnote": "Real behavior: Pause leaves admitted in-flight work running and blocks new requests locally with HTTP 503. Resume restores forwarding immediately.",
    "simStateActive": "Connected",
    "simStatePaused": "Paused",
    "simStateError": "Control unconfirmed",
    "simErrMsg": "HTTP 503 Control unconfirmed — gate file missing or malformed. On a real host, stop companion.py, reset magpie-rust.gate to \"active 0\", and restart the gateway.",
    "simLogInit1": "forwarded → mock.local (simulated)",
    "simLogInit2": "in-flight request admitted (simulated)",
    "simLogPauseInflight": "Pause set: in-flight request finished (200 OK)",
    "simLogPauseBlock": "gateway_paused — blocked locally, upstream not called",
    "simLogResume": "Resume set: forwarding restored",
    "simLogForward": "forwarded → mock.local",
    "simLogError": "Control unconfirmed — check --control-dir / magpie-rust.gate",
    "simLogRecovered": "Recovered: gate reset to active 0"
  },
  "zh-CN": {
    "navStart": "快速开始",
    "navDemo": "交互演示",
    "tabPhone": "手机 · 配对",
    "tabDesktop": "电脑 · 安装",
    "phoneTitle": "用已安装的网关配对",
    "phoneSub": "网关留在电脑 127.0.0.1。在可信局域网内，满足以下三个真实前提即可在手机上配对。",
    "phoneBadge": "PWA · 局域网 HTTPS",
    "phoneStep1Title": "可信 HTTPS 证书",
    "phoneStep1Body": "在同一台电脑运行 companion.py（HTTPS :9443），证书须受本手机信任，且 SAN 包含该电脑的局域网私网 IP。",
    "phoneStep2Title": "一次性链接或二维码",
    "phoneStep2Body": "120 秒内扫描终端二维码（或粘贴一次 HTTPS 链接）。链接不含上游密钥，仅换取一个 24 小时 HttpOnly 会话。",
    "phoneStep3Title": "可选控制",
    "phoneStep3Body": "默认只读。若需在手机上暂停或恢复，电脑端的网关与 companion 必须共用同一个 --control-dir。",
    "troubleTitle": "配对或控制失败？点击你看到的提示：",
    "troubleExpiredBtn": "二维码过期 / 请重新配对",
    "troubleCertBtn": "HTTPS / 证书被拦截",
    "troubleControlBtn": "没有暂停按钮 / 操作未确认",
    "troubleExpiredHead": "一次性链接已过期或已被使用",
    "troubleExpiredBody": "二维码片段仅限 120 秒内单次兑换。请在电脑端重启 companion.py 生成新二维码，避免先在别的浏览器打开链接。",
    "troubleCertHead": "证书不受信任或局域网 IP 不匹配",
    "troubleCertBody": "手机必须信任签发该证书的 CA，且证书 SAN 须包含电脑的私有 IPv4 地址（RFC 1918）。请确认处于同一局域网后重试。",
    "troubleControlHead": "当前为只读模式，或门控文件未确认",
    "troubleControlBody": "未同时传入相同 --control-dir 时，暂停/恢复按钮不会显示。若提示「操作未确认 (503)」，请先停掉 companion.py，将 magpie-rust.gate 重置为 active 0 后重启。",
    "noPcTitle": "还没有在电脑上安装 Magpie-Rust？",
    "noPcBody": "现在就可以在下方安全体验一次暂停与恢复，或复制桌面端下载链接发到 macOS、Windows 或 Linux 电脑。",
    "tryDemoCta": "体验暂停与恢复演示",
    "copyReleaseLink": "复制电脑端下载链接",
    "copiedLink": "✓ 已复制链接",
    "seeDesktopSteps": "查看电脑端步骤",
    "androidTestBadge": "Android APK · 正式离线签名",
    "androidTestNote": "本地离线固定密钥签名 APK（非应用商店上架）。侧载前请核对 .sha256 与固定公钥指纹，或直接使用局域网 PWA。",
    "androidTestLink": "下载 Android APK ↗",
    "desktopStartTitle": "按你的系统下载安装，并确认网关已在运行",
    "desktopStartSub": "优先选择对应系统的 Magpie-Rust Desktop v0.12.2 安装包或 CLI，在接入客户端前先于本机验证。",
    "osDownloadMac": "下载 macOS arm64 安装包 (.dmg)",
    "osDownloadWin": "下载 Windows x64 安装包 (.msi)",
    "osDownloadLinux": "下载 Linux x64 安装包 (.AppImage)",
    "osMetaMac": "v0.12.2 未签名安装包 · 请核对 SHA256SUMS.txt · 也可用下方 install.sh 安装 CLI。",
    "osMetaWin": "v0.12.2 未签名安装包（Releases 另含 .exe 与 CLI .zip）· 请用 Get-FileHash 校验。",
    "osMetaLinux": "v0.12.2 未签名 AppImage（Releases 另含 .deb 与 CLI .tar.gz）· 请核对 SHA256SUMS.txt。",
    "osDetected": "已匹配当前系统",
    "verifyStep1Title": "桌面窗口与托盘状态",
    "verifyStep1Body": "打开 Magpie-Rust Desktop 后，确认顶部状态显示 Running on 127.0.0.1:8787。关闭窗口后托盘菜单仍保持运行。",
    "verifyStep2Title": "检查 /healthz",
    "verifyStep2Body": "运行 curl http://127.0.0.1:8787/healthz，返回 200 ok 即说明本地网关正在监听（不请求上游）。",
    "verifyStep3Title": "运行 magpie-rust doctor",
    "verifyStep3Body": "一次性核对端口可达性、TCP 延迟以及 Claude Code、Codex 或 OpenCode 的接入配置。",
    "demoTitle": "用真实界面体验暂停与恢复",
    "demoBadge": "交互演示 · 纯页面模拟 · 绝不连接访客本机",
    "demoLead": "下方直接展示 Magpie-Rust 手机伴侣的真实控制界面。所有状态均在当前页面内存模拟，绝不访问你的本机或发起任何网络请求。",
    "demoTag": "演示",
    "simLabel": "网关 · 局域网（模拟）",
    "simRoute": "最近使用的上游",
    "simGate": "门控文件",
    "simRecent": "最近请求",
    "simBlocked": "暂停拦截",
    "demoPause": "暂停",
    "demoResume": "恢复",
    "demoSend": "发送一条模拟请求",
    "demoSimError": "模拟控制失败",
    "demoRecover": "重置门控为 active 0",
    "simLogTitle": "模拟网关处理结果",
    "simLogBadge": "127.0.0.1:8787（模拟）",
    "simFootnote": "真实行为说明：暂停会让已放行的在途请求完成，同时在本地以 HTTP 503 拦截新请求；恢复后立即恢复转发。",
    "simStateActive": "已连接",
    "simStatePaused": "已暂停",
    "simStateError": "操作未确认",
    "simErrMsg": "HTTP 503 操作未确认 — 门控文件缺失或格式异常。在真实主机上请先停止 companion.py，将 magpie-rust.gate 重置为 active 0 并重启网关。",
    "simLogInit1": "已转发 → mock.local（模拟）",
    "simLogInit2": "在途请求已放行（模拟）",
    "simLogPauseInflight": "已切换暂停：在途请求正常完成 (200 OK)",
    "simLogPauseBlock": "gateway_paused — 本地拦截，未发往上游",
    "simLogResume": "已恢复运行：重新放行新请求",
    "simLogForward": "已转发 → mock.local",
    "simLogError": "操作未确认 — 请检查 --control-dir / magpie-rust.gate",
    "simLogRecovered": "已恢复：门控文件重置为 active 0"
  },
  "zh-TW": {
    "navStart": "快速開始",
    "navDemo": "互動演示",
    "tabPhone": "手機 · 配對",
    "tabDesktop": "電腦 · 安裝",
    "phoneTitle": "與已安裝的閘道配對",
    "phoneSub": "閘道維持在本機 127.0.0.1。在可信區域網路內，滿足以下三個實際前提即可在手機配對。",
    "phoneBadge": "PWA · 區網 HTTPS",
    "phoneStep1Title": "可信 HTTPS 憑證",
    "phoneStep1Body": "在同一台電腦執行 companion.py（HTTPS :9443），憑證須受本手機信任，且 SAN 包含該電腦的私有區網 IP。",
    "phoneStep2Title": "一次性連結或 QR Code",
    "phoneStep2Body": "120 秒內掃描終端機 QR Code（或貼上一次 HTTPS 連結）。連結不含上游金鑰，僅建立一個 24 小時 HttpOnly 工作階段。",
    "phoneStep3Title": "選用控制",
    "phoneStep3Body": "預設為唯讀。若要在手機上暫停或恢復，電腦端的閘道與 companion 必須共用同一個 --control-dir。",
    "troubleTitle": "配對或控制失敗？點選你看到的狀態：",
    "troubleExpiredBtn": "QR 過期 / 請重新配對",
    "troubleCertBtn": "HTTPS / 憑證遭封鎖",
    "troubleControlBtn": "沒有暫停鈕 / 操作未確認",
    "troubleExpiredHead": "一次性連結已過期或已使用",
    "troubleExpiredBody": "QR 片段僅限 120 秒內單次兌換。請在電腦端重新啟動 companion.py 取得新 QR，勿先在其他瀏覽器開啟連結。",
    "troubleCertHead": "憑證不受信任或區網 IP 不符",
    "troubleCertBody": "手機必須信任簽發該憑證的 CA，且憑證 SAN 須包含電腦的私有 IPv4 位址（RFC 1918）。確認同區網後再重試。",
    "troubleControlHead": "目前為唯讀模式，或閘控檔未確認",
    "troubleControlBody": "未同時指定相同 --control-dir 時不會顯示控制鈕。若出現「操作未確認 (503)」，請停止 companion.py，將 magpie-rust.gate 重設為 active 0 並重啟。",
    "noPcTitle": "電腦上還沒安裝 Magpie-Rust？",
    "noPcBody": "現在即可在下方安全體驗暫停與恢復，或複製桌面端下載連結傳到 macOS、Windows 或 Linux 電腦。",
    "tryDemoCta": "體驗暫停與恢復演示",
    "copyReleaseLink": "複製電腦端下載連結",
    "copiedLink": "✓ 已複製連結",
    "seeDesktopSteps": "查看電腦端步驟",
    "androidTestBadge": "Android APK · 正式離線簽署",
    "androidTestNote": "本機離線固定金鑰簽署 APK（非商店上架版本）。側載前請核對 .sha256 與固定憑證指紋，或直接使用區網 PWA。",
    "androidTestLink": "下載 Android APK ↗",
    "desktopStartTitle": "依系統下載安裝，並確認閘道正在執行",
    "desktopStartSub": "選擇對應系統的 Magpie-Rust Desktop v0.12.2 安裝檔或 CLI，在連接用戶端前先於本機確認。",
    "osDownloadMac": "下載 macOS arm64 安裝檔 (.dmg)",
    "osDownloadWin": "下載 Windows x64 安裝檔 (.msi)",
    "osDownloadLinux": "下載 Linux x64 安裝檔 (.AppImage)",
    "osMetaMac": "v0.12.2 未簽署安裝檔 · 請核對 SHA256SUMS.txt · 亦可用 install.sh 安裝 CLI。",
    "osMetaWin": "v0.12.2 未簽署安裝檔（Releases 另含 .exe 與 CLI .zip）· 請用 Get-FileHash 驗證。",
    "osMetaLinux": "v0.12.2 未簽署 AppImage（Releases 另含 .deb 與 CLI .tar.gz）· 請核對 SHA256SUMS.txt。",
    "osDetected": "已符合目前系統",
    "verifyStep1Title": "桌面視窗與系統匣",
    "verifyStep1Body": "開啟 Magpie-Rust Desktop 後，確認頂部顯示 Running on 127.0.0.1:8787。關閉視窗後系統匣選單仍會維持執行。",
    "verifyStep2Title": "檢查 /healthz",
    "verifyStep2Body": "執行 curl http://127.0.0.1:8787/healthz，回傳 200 ok 表示本機閘道正在監聽（不會連線到上游）。",
    "verifyStep3Title": "執行 magpie-rust doctor",
    "verifyStep3Body": "一次確認連接埠、TCP 延遲與 Claude Code、Codex 或 OpenCode 的連線設定。",
    "demoTitle": "以實際介面體驗暫停與恢復",
    "demoBadge": "互動演示 · 純頁面模擬 · 絕不連線本機",
    "demoLead": "下方呈現 Magpie-Rust 手機端實際控制介面。所有狀態皆在瀏覽器記憶體內模擬，絕不連線你的電腦或發出網路請求。",
    "demoTag": "演示",
    "simLabel": "閘道 · 區網（模擬）",
    "simRoute": "最近使用的上游",
    "simGate": "閘控檔案",
    "simRecent": "最近請求",
    "simBlocked": "暫停攔截",
    "demoPause": "暫停",
    "demoResume": "恢復",
    "demoSend": "送出一筆模擬請求",
    "demoSimError": "模擬控制錯誤",
    "demoRecover": "重設閘控為 active 0",
    "simLogTitle": "模擬閘道處理結果",
    "simLogBadge": "127.0.0.1:8787（模擬）",
    "simFootnote": "實際行為：暫停會讓已放行的進行中請求完成，並於本機以 HTTP 503 攔截新請求；恢復後立即恢復轉發。",
    "simStateActive": "已連線",
    "simStatePaused": "已暫停",
    "simStateError": "操作未確認",
    "simErrMsg": "HTTP 503 操作未確認 — 閘控檔遺失或格式錯誤。在真實主機上請先停止 companion.py，將 magpie-rust.gate 重設為 active 0 並重啟閘道。",
    "simLogInit1": "已轉發 → mock.local（模擬）",
    "simLogInit2": "進行中請求已放行（模擬）",
    "simLogPauseInflight": "已切換暫停：進行中請求正常完成 (200 OK)",
    "simLogPauseBlock": "gateway_paused — 本機攔截，未送往上游",
    "simLogResume": "已恢復執行：重新放行新請求",
    "simLogForward": "已轉發 → mock.local",
    "simLogError": "操作未確認 — 請檢查 --control-dir / magpie-rust.gate",
    "simLogRecovered": "已恢復：閘控檔重設為 active 0"
  },
  "ja": {
    "navStart": "はじめる",
    "navDemo": "デモ",
    "tabPhone": "スマホ · ペアリング",
    "tabDesktop": "PC · インストール",
    "phoneTitle": "導入済みゲートウェイとペアリング",
    "phoneSub": "ゲートウェイは PC の 127.0.0.1 に置いたまま、信頼できる LAN 上で次の 3 つの前提を満たして接続します。",
    "phoneBadge": "PWA · LAN HTTPS",
    "phoneStep1Title": "信頼済み HTTPS 証明書",
    "phoneStep1Body": "同じ PC で companion.py（HTTPS :9443）を起動します。スマホが信頼する証明書で、SAN に PC のプライベート IP を含める必要があります。",
    "phoneStep2Title": "使い捨てリンクまたは QR",
    "phoneStep2Body": "120 秒以内に端末の QR を読み取るか HTTPS リンクを一度貼り付けます。API キーは含まれず、24 時間の HttpOnly セッションのみ作成されます。",
    "phoneStep3Title": "任意の操作権限",
    "phoneStep3Body": "既定は読み取り専用です。スマホから一時停止・再開するには、ゲートウェイと companion で同じ --control-dir を指定します。",
    "troubleTitle": "うまく接続・操作できない場合は状態を選択：",
    "troubleExpiredBtn": "QR 期限切れ / 再ペアリング",
    "troubleCertBtn": "HTTPS / 証明書エラー",
    "troubleControlBtn": "停止ボタンなし / 未確認",
    "troubleExpiredHead": "使い捨てリンクの期限切れまたは使用済み",
    "troubleExpiredBody": "QR は 120 秒以内に 1 回のみ有効です。PC 側で companion.py を再起動して新しい QR を出し、別ブラウザで先に開かないでください。",
    "troubleCertHead": "証明書が未信頼、または LAN IP が不一致",
    "troubleCertBody": "スマホ側で発行元 CA を信頼し、証明書の SAN に PC のプライベート IPv4（RFC 1918）が含まれているか確認してください。",
    "troubleControlHead": "読み取り専用、またはゲートファイル異常",
    "troubleControlBody": "同じ --control-dir を指定しない限り操作ボタンは出ません。503 未確認が出る場合は companion.py を止め、magpie-rust.gate を active 0 に戻して再起動します。",
    "noPcTitle": "まだ PC に Magpie-Rust がありませんか？",
    "noPcBody": "下の安全なデモで一時停止と再開をすぐ試すか、macOS / Windows / Linux 用のダウンロードリンクをコピーできます。",
    "tryDemoCta": "一時停止・再開デモを試す",
    "copyReleaseLink": "PC 向けリンクをコピー",
    "copiedLink": "✓ コピーしました",
    "seeDesktopSteps": "PC 手順を見る",
    "androidTestBadge": "Android APK · 正式オフライン署名",
    "androidTestNote": "ローカル固定鍵で署名された正式 APK です（ストア配信ではありません）。導入前に .sha256 と固定証明書指紋を確認するか、LAN PWA をご利用ください。",
    "androidTestLink": "Android APK をダウンロード ↗",
    "desktopStartTitle": "お使いの OS 向けに入手し、稼働を確認",
    "desktopStartSub": "OS を選んで Magpie-Rust Desktop v0.12.2 または CLI を導入し、クライアント接続前にローカル稼働を確認します。",
    "osDownloadMac": "macOS arm64 版をダウンロード (.dmg)",
    "osDownloadWin": "Windows x64 版をダウンロード (.msi)",
    "osDownloadLinux": "Linux x64 版をダウンロード (.AppImage)",
    "osMetaMac": "v0.12.2 未署名インストーラー · SHA256SUMS.txt を確認 · CLI は install.sh でも導入可。",
    "osMetaWin": "v0.12.2 未署名インストーラー（Releases に .exe と CLI .zip もあり）· Get-FileHash で検証。",
    "osMetaLinux": "v0.12.2 未署名 AppImage（Releases に .deb と CLI .tar.gz もあり）· SHA256SUMS.txt を確認。",
    "osDetected": "現在の OS 向け",
    "verifyStep1Title": "ウィンドウとトレイ表示",
    "verifyStep1Body": "起動後、上部に Running on 127.0.0.1:8787 と表示されることを確認します。ウィンドウを閉じてもトレイで稼働します。",
    "verifyStep2Title": "/healthz を確認",
    "verifyStep2Body": "curl http://127.0.0.1:8787/healthz が 200 ok を返せばローカル稼働中です（転送先には接続しません）。",
    "verifyStep3Title": "magpie-rust doctor を実行",
    "verifyStep3Body": "ポート到達性、TCP 遅延、Claude Code / Codex / OpenCode の接続設定をまとめて確認します。",
    "demoTitle": "一時停止と再開を実画面で体験",
    "demoBadge": "インタラクティブデモ · 画面内模擬 · ローカル接続なし",
    "demoLead": "実際のモバイル伴侶 UI で一時停止と再開の結果を試せます。すべてブラウザ内の模擬状態で動作し、端末への接続や通信は一切行いません。",
    "demoTag": "デモ",
    "simLabel": "ゲートウェイ · LAN（模擬）",
    "simRoute": "直近の転送先",
    "simGate": "ゲート状態",
    "simRecent": "最近のリクエスト",
    "simBlocked": "停止中ブロック",
    "demoPause": "一時停止",
    "demoResume": "再開",
    "demoSend": "模擬リクエスト送信",
    "demoSimError": "制御エラーを模擬",
    "demoRecover": "active 0 に復旧",
    "simLogTitle": "模擬ゲートウェイの処理結果",
    "simLogBadge": "127.0.0.1:8787（模擬）",
    "simFootnote": "実動作：一時停止は処理中の通信を完了させ、新規リクエストのみローカルで HTTP 503 拒否します。再開で即座に転送が戻ります。",
    "simStateActive": "接続済み",
    "simStatePaused": "一時停止中",
    "simStateError": "操作未確認",
    "simErrMsg": "HTTP 503 操作未確認 — ゲートファイルが欠損または不正です。実環境では companion.py を止め、magpie-rust.gate を active 0 に戻して再起動してください。",
    "simLogInit1": "転送済み → mock.local（模擬）",
    "simLogInit2": "処理中リクエストを受理（模擬）",
    "simLogPauseInflight": "一時停止設定：処理中リクエストは完了 (200 OK)",
    "simLogPauseBlock": "gateway_paused — ローカル拒否（転送先未接続）",
    "simLogResume": "再開設定：新規転送を再開",
    "simLogForward": "転送済み → mock.local",
    "simLogError": "操作未確認 — --control-dir / magpie-rust.gate を確認",
    "simLogRecovered": "復旧完了：active 0 にリセット"
  },
  "ko": {
    "navStart": "시작하기",
    "navDemo": "데모",
    "tabPhone": "휴대폰 · 페어링",
    "tabDesktop": "데스크톱 · 설치",
    "phoneTitle": "설치된 게이트웨이와 페어링",
    "phoneSub": "게이트웨이는 PC의 127.0.0.1에 유지합니다. 신뢰하는 LAN에서 아래 세 가지 실제 조건을 갖추면 바로 페어링할 수 있습니다.",
    "phoneBadge": "PWA · LAN HTTPS",
    "phoneStep1Title": "신뢰할 수 있는 HTTPS",
    "phoneStep1Body": "같은 PC에서 companion.py(HTTPS :9443)를 실행하세요. 휴대폰이 신뢰하는 인증서와 사설 LAN IP가 SAN에 포함되어야 합니다.",
    "phoneStep2Title": "일회용 링크 또는 QR",
    "phoneStep2Body": "120초 안에 터미널 QR을 스캔하거나 HTTPS 링크를 한 번 붙여넣으세요. API 키는 포함되지 않으며 24시간 HttpOnly 세션만 생성됩니다.",
    "phoneStep3Title": "선택적 제어",
    "phoneStep3Body": "기본은 읽기 전용입니다. 휴대폰에서 일시 중지·재개하려면 게이트웨이와 companion 모두 같은 --control-dir로 실행해야 합니다.",
    "troubleTitle": "페어링 또는 제어가 안 되나요? 화면의 상태를 선택하세요:",
    "troubleExpiredBtn": "QR 만료 / 다시 페어링",
    "troubleCertBtn": "HTTPS / 인증서 차단",
    "troubleControlBtn": "일시 중지 없음 / 미확인",
    "troubleExpiredHead": "일회용 링크가 만료되었거나 이미 사용됨",
    "troubleExpiredBody": "QR 토큰은 120초 동안 한 번만 사용할 수 있습니다. PC에서 companion.py를 다시 시작해 새 QR을 만들고 다른 브라우저에서 먼저 열지 마세요.",
    "troubleCertHead": "인증서 미신뢰 또는 LAN IP 불일치",
    "troubleCertBody": "휴대폰이 인증서 CA를 신뢰해야 하며 SAN에 PC의 사설 IPv4(RFC 1918)가 들어 있어야 합니다. 같은 LAN인지 확인 후 다시 시도하세요.",
    "troubleControlHead": "읽기 전용 모드 또는 게이트 파일 오류",
    "troubleControlBody": "두 프로세스가 같은 --control-dir을 쓰지 않으면 제어 버튼이 숨겨집니다. 503 미확인이 뜨면 companion.py를 중지하고 magpie-rust.gate를 active 0으로 되돌린 뒤 재시작하세요.",
    "noPcTitle": "아직 PC에 Magpie-Rust이 없나요?",
    "noPcBody": "아래 안전한 데모에서 일시 중지와 재개를 바로 체험하거나, macOS·Windows·Linux용 다운로드 링크를 복사해 두세요.",
    "tryDemoCta": "일시 중지·재개 데모 체험",
    "copyReleaseLink": "PC 다운로드 링크 복사",
    "copiedLink": "✓ 링크 복사됨",
    "seeDesktopSteps": "PC 설치 단계 보기",
    "androidTestBadge": "Android APK · 정식 오프라인 서명",
    "androidTestNote": "로컬 고정 키로 서명된 정식 APK입니다(스토어 배포 아님). 설치 전 .sha256과 고정 인증서 지문을 확인하거나 LAN PWA를 사용하세요.",
    "androidTestLink": "Android APK 다운로드 ↗",
    "desktopStartTitle": "운영체제에 맞게 설치하고 실행 상태를 확인하세요",
    "desktopStartSub": "OS를 선택해 Magpie-Rust Desktop v0.12.2 또는 CLI를 설치한 뒤, 클라이언트 연결 전에 로컬 동작을 확인합니다.",
    "osDownloadMac": "macOS arm64 다운로드 (.dmg)",
    "osDownloadWin": "Windows x64 다운로드 (.msi)",
    "osDownloadLinux": "Linux x64 다운로드 (.AppImage)",
    "osMetaMac": "v0.12.2 미서명 설치 파일 · SHA256SUMS.txt 확인 · install.sh로 CLI 설치 가능.",
    "osMetaWin": "v0.12.2 미서명 설치 파일(Releases에 .exe, CLI .zip 포함) · Get-FileHash로 검증.",
    "osMetaLinux": "v0.12.2 미서명 AppImage(Releases에 .deb, CLI .tar.gz 포함) · SHA256SUMS.txt 확인.",
    "osDetected": "현재 OS에 맞춤",
    "verifyStep1Title": "데스크톱 창 및 트레이",
    "verifyStep1Body": "실행 후 상단에 Running on 127.0.0.1:8787이 표시되는지 확인하세요. 창을 닫아도 트레이 메뉴는 계속 실행됩니다.",
    "verifyStep2Title": "/healthz 확인",
    "verifyStep2Body": "curl http://127.0.0.1:8787/healthz가 200 ok를 반환하면 로컬 게이트웨이가 정상 대기 중입니다(업스트림 미호출).",
    "verifyStep3Title": "magpie-rust doctor 실행",
    "verifyStep3Body": "포트 연결, TCP 지연 시간 및 Claude Code, Codex, OpenCode 연결 설정을 한 번에 점검합니다.",
    "demoTitle": "실제 화면으로 일시 중지와 재개 보기",
    "demoBadge": "대화형 데모 · 페이지 내 시뮬레이션 · 로컬 연결 없음",
    "demoLead": "실제 Magpie-Rust 모바일 제어 UI에서 일시 중지와 재개 결과를 확인해 보세요. 모든 상태는 페이지 내부 시뮬레이션이며 방문자 PC에 절대 연결하지 않습니다.",
    "demoTag": "데모",
    "simLabel": "게이트웨이 · LAN (시뮬레이션)",
    "simRoute": "최근 업스트림",
    "simGate": "게이트 파일",
    "simRecent": "최근 요청",
    "simBlocked": "일시 중지 차단",
    "demoPause": "일시 중지",
    "demoResume": "재개",
    "demoSend": "샘플 요청 보내기",
    "demoSimError": "제어 오류 시뮬레이션",
    "demoRecover": "active 0으로 복구",
    "simLogTitle": "시뮬레이션 게이트웨이 결과",
    "simLogBadge": "127.0.0.1:8787 (모의)",
    "simFootnote": "실제 동작: 일시 중지는 이미 수락된 요청을 마치고 새 요청만 로컬에서 HTTP 503으로 차단합니다. 재개하면 즉시 전달이 복구됩니다.",
    "simStateActive": "연결됨",
    "simStatePaused": "일시 중지됨",
    "simStateError": "작업 미확인",
    "simErrMsg": "HTTP 503 작업 미확인 — 게이트 파일이 없거나 손상되었습니다. 실제 PC에서는 companion.py를 중지하고 magpie-rust.gate를 active 0으로 재설정한 뒤 재시작하세요.",
    "simLogInit1": "전달됨 → mock.local (시뮬레이션)",
    "simLogInit2": "진행 중 요청 수락됨 (시뮬레이션)",
    "simLogPauseInflight": "일시 중지 설정: 진행 중 요청 정상 완료 (200 OK)",
    "simLogPauseBlock": "gateway_paused — 로컬 차단, 업스트림 미호출",
    "simLogResume": "재개 설정: 전달 복구됨",
    "simLogForward": "전달됨 → mock.local",
    "simLogError": "작업 미확인 — --control-dir / magpie-rust.gate 확인",
    "simLogRecovered": "복구 완료: active 0으로 초기화"
  },
  "es": {
    "navStart": "Empezar",
    "navDemo": "Demo",
    "tabPhone": "Móvil · Vincular",
    "tabDesktop": "Escritorio · Instalar",
    "phoneTitle": "Vincular con tu pasarela instalada",
    "phoneSub": "Mantén la pasarela en 127.0.0.1. Vincula este teléfono en tu red local de confianza con tres requisitos reales.",
    "phoneBadge": "PWA · HTTPS en LAN",
    "phoneStep1Title": "HTTPS de confianza en LAN",
    "phoneStep1Body": "Ejecuta companion.py en el mismo equipo por HTTPS (:9443) con un certificado en el que confíe este teléfono y la IP privada en su SAN.",
    "phoneStep2Title": "Enlace o QR de un solo uso",
    "phoneStep2Body": "Escanea el QR del terminal en 120 segundos (o pega el enlace HTTPS una vez). No incluye claves de API; crea una sesión HttpOnly de 24 h.",
    "phoneStep3Title": "Controles opcionales",
    "phoneStep3Body": "Solo lectura por defecto. Para pausar o reanudar desde el móvil, inicia la pasarela y companion.py con el mismo --control-dir.",
    "troubleTitle": "¿Falló la vinculación o el control? Elige lo que ves:",
    "troubleExpiredBtn": "QR caducado / Volver a vincular",
    "troubleCertBtn": "HTTPS / Certificado bloqueado",
    "troubleControlBtn": "Sin pausa / No confirmado",
    "troubleExpiredHead": "El enlace de un solo uso caducó o ya se usó",
    "troubleExpiredBody": "Cada fragmento QR sirve una vez durante 120 segundos. Reinicia companion.py en el ordenador para generar uno nuevo y no lo abras antes en otro navegador.",
    "troubleCertHead": "Certificado no confiable o IP de LAN distinta",
    "troubleCertBody": "El teléfono debe confiar en la CA emisora y el SAN debe incluir la IPv4 privada (RFC 1918). Comprueba que estás en la misma LAN y reintenta.",
    "troubleControlHead": "Modo solo lectura o archivo de control sin confirmar",
    "troubleControlBody": "Los botones se ocultan salvo que ambos procesos compartan --control-dir. Ante 503 sin confirmar, detén companion.py, restablece magpie-rust.gate a \"active 0\" y reinicia.",
    "noPcTitle": "¿Aún no tienes Magpie-Rust en un ordenador?",
    "noPcBody": "Prueba ahora la demo segura de Pausa y Reanudación abajo, o copia el enlace de descarga para abrirlo en macOS, Windows o Linux.",
    "tryDemoCta": "Probar demo de Pausa y Reanudación",
    "copyReleaseLink": "Copiar enlace de escritorio",
    "copiedLink": "✓ Enlace copiado",
    "seeDesktopSteps": "Ver pasos de escritorio",
    "androidTestBadge": "APK Android · Firma oficial offline",
    "androidTestNote": "APK firmado offline con clave oficial (no publicado en tienda). Verifica su .sha256 y la huella del certificado antes de instalarlo, o usa la PWA en LAN.",
    "androidTestLink": "Descargar APK Android ↗",
    "desktopStartTitle": "Instala para tu sistema y confirma que funciona",
    "desktopStartSub": "Elige tu sistema para descargar Magpie-Rust Desktop v0.12.2 o usar la CLI. Comprueba la pasarela en local antes de conectar clientes.",
    "osDownloadMac": "Descargar para macOS arm64 (.dmg)",
    "osDownloadWin": "Descargar para Windows x64 (.msi)",
    "osDownloadLinux": "Descargar para Linux x64 (.AppImage)",
    "osMetaMac": "Instalador v0.12.2 sin firmar · Verifica SHA256SUMS.txt · CLI también disponible con install.sh.",
    "osMetaWin": "Instalador v0.12.2 sin firmar (.exe y CLI .zip en Releases) · Verifica con Get-FileHash.",
    "osMetaLinux": "AppImage v0.12.2 sin firmar (.deb y CLI .tar.gz en Releases) · Verifica SHA256SUMS.txt.",
    "osDetected": "Recomendado para tu sistema",
    "verifyStep1Title": "Ventana y bandeja",
    "verifyStep1Body": "Al abrir Magpie-Rust Desktop, comprueba que el indicador superior muestre Running on 127.0.0.1:8787. Cerrar la ventana mantiene activa la bandeja.",
    "verifyStep2Title": "Comprueba /healthz",
    "verifyStep2Body": "Ejecuta curl http://127.0.0.1:8787/healthz — 200 ok confirma que la pasarela escucha en local (no contacta al destino).",
    "verifyStep3Title": "Ejecuta magpie-rust doctor",
    "verifyStep3Body": "Verifica el puerto, la latencia TCP y la configuración de Claude Code, Codex u OpenCode antes de empezar.",
    "demoTitle": "Prueba Pausa y Reanudación en la interfaz real",
    "demoBadge": "DEMO INTERACTIVA · SOLO SIMULACIÓN · SIN CONEXIÓN LOCAL",
    "demoLead": "Prueba abajo la interfaz real de Magpie-Rust Companion. Todo el estado se simula en esta página: nunca se conecta a tu equipo ni envía solicitudes de red.",
    "demoTag": "DEMO",
    "simLabel": "PASARELA · LAN (SIMULADO)",
    "simRoute": "Último destino",
    "simGate": "Archivo de control",
    "simRecent": "Solicitudes recientes",
    "simBlocked": "Bloqueos en pausa",
    "demoPause": "Pausar",
    "demoResume": "Reanudar",
    "demoSend": "Enviar solicitud de prueba",
    "demoSimError": "Simular error de control",
    "demoRecover": "Restablecer a active 0",
    "simLogTitle": "Resultado simulado de la pasarela",
    "simLogBadge": "127.0.0.1:8787 (simulado)",
    "simFootnote": "Comportamiento real: Pausar deja terminar el trabajo en curso y bloquea localmente las nuevas solicitudes con HTTP 503. Reanudar restaura el envío al instante.",
    "simStateActive": "Conectado",
    "simStatePaused": "En pausa",
    "simStateError": "Control no confirmado",
    "simErrMsg": "HTTP 503 Control no confirmado — archivo de control ausente o dañado. En un equipo real, detén companion.py, pon \"active 0\" en magpie-rust.gate y reinicia.",
    "simLogInit1": "reenviado → mock.local (simulado)",
    "simLogInit2": "solicitud en curso admitida (simulado)",
    "simLogPauseInflight": "Pausa activada: la solicitud en curso terminó (200 OK)",
    "simLogPauseBlock": "gateway_paused — bloqueado en local, sin llamar al destino",
    "simLogResume": "Reanudado: reenvío restablecido",
    "simLogForward": "reenviado → mock.local",
    "simLogError": "Control no confirmado — revisa --control-dir / magpie-rust.gate",
    "simLogRecovered": "Recuperado: archivo restablecido a active 0"
  },
  "de": {
    "navStart": "Erste Schritte",
    "navDemo": "Demo",
    "tabPhone": "Handy · Koppeln",
    "tabDesktop": "Desktop · Installieren",
    "phoneTitle": "Mit installiertem Gateway koppeln",
    "phoneSub": "Das Gateway bleibt auf 127.0.0.1. Mit diesen drei realen Voraussetzungen koppelst du das Handy sicher im lokalen Netzwerk.",
    "phoneBadge": "PWA · LAN-HTTPS",
    "phoneStep1Title": "Vertrauenswürdiges HTTPS im LAN",
    "phoneStep1Body": "Starte companion.py auf demselben Rechner über HTTPS (:9443) mit einem vom Handy vertrauten Zertifikat samt privater LAN-IP im SAN.",
    "phoneStep2Title": "Einmal-Link oder QR-Code",
    "phoneStep2Body": "Scanne den Terminal-QR innerhalb von 120 Sekunden (oder füge den HTTPS-Link einmal ein). Enthält keinen API-Schlüssel; erstellt eine 24h-HttpOnly-Sitzung.",
    "phoneStep3Title": "Optionale Steuerung",
    "phoneStep3Body": "Standardmäßig schreibgeschützt. Zum Pausieren/Fortsetzen müssen Gateway und companion.py dasselbe --control-dir nutzen.",
    "troubleTitle": "Koppeln oder Steuerung fehlgeschlagen? Wähle die Meldung:",
    "troubleExpiredBtn": "QR abgelaufen / Neu koppeln",
    "troubleCertBtn": "HTTPS / Zertifikat blockiert",
    "troubleControlBtn": "Kein Pause-Button / Unbestätigt",
    "troubleExpiredHead": "Einmal-Link abgelaufen oder bereits verwendet",
    "troubleExpiredBody": "Jeder QR-Link gilt einmalig für 120 Sekunden. Starte companion.py auf dem Rechner neu für einen frischen QR und öffne ihn nicht zuerst in einem anderen Browser.",
    "troubleCertHead": "Zertifikat nicht vertraut oder LAN-IP stimmt nicht",
    "troubleCertBody": "Das Handy muss der ausstellenden CA vertrauen und die private IPv4 (RFC 1918) muss im Zertifikats-SAN stehen. Prüfe das LAN und versuche es erneut.",
    "troubleControlHead": "Schreibschutz aktiv oder Gate-Datei unbestätigt",
    "troubleControlBody": "Steuerbuttons erscheinen nur mit gemeinsamem --control-dir. Bei 503 Unbestätigt stoppe companion.py, setze magpie-rust.gate auf \"active 0\" und starte neu.",
    "noPcTitle": "Noch kein Rechner mit Magpie-Rust eingerichtet?",
    "noPcBody": "Teste unten direkt die sichere Pause-&-Fortsetzen-Demo oder kopiere den Desktop-Link für macOS, Windows oder Linux.",
    "tryDemoCta": "Pause-&-Fortsetzen-Demo testen",
    "copyReleaseLink": "Desktop-Link kopieren",
    "copiedLink": "✓ Link kopiert",
    "seeDesktopSteps": "Desktop-Schritte zeigen",
    "androidTestBadge": "Android-APK · Offiziell offline signiert",
    "androidTestNote": "Offline mit dem offiziellen Release-Schlüssel signiertes APK (kein Store-Listing). Prüfe .sha256 und Zertifikats-Fingerabdruck vor der Installation oder nutze die LAN-PWA.",
    "androidTestLink": "Android-APK herunterladen ↗",
    "desktopStartTitle": "Für dein System laden und Betrieb prüfen",
    "desktopStartSub": "Wähle dein Betriebssystem für Magpie-Rust Desktop v0.12.2 oder die CLI. Prüfe das Gateway lokal, bevor du Clients verbindest.",
    "osDownloadMac": "Für macOS arm64 laden (.dmg)",
    "osDownloadWin": "Für Windows x64 laden (.msi)",
    "osDownloadLinux": "Für Linux x64 laden (.AppImage)",
    "osMetaMac": "Unsigniertes v0.12.2-Paket · SHA256SUMS.txt prüfen · CLI auch per install.sh.",
    "osMetaWin": "Unsigniertes v0.12.2-Paket (.exe und CLI-.zip unter Releases) · Mit Get-FileHash prüfen.",
    "osMetaLinux": "Unsigniertes v0.12.2-AppImage (.deb und CLI-.tar.gz unter Releases) · SHA256SUMS.txt prüfen.",
    "osDetected": "Passend zu deinem System",
    "verifyStep1Title": "Desktop-Fenster & Tray",
    "verifyStep1Body": "Prüfe nach dem Start oben auf Running on 127.0.0.1:8787. Schließt du das Fenster, bleibt das Tray-Menü aktiv.",
    "verifyStep2Title": "/healthz prüfen",
    "verifyStep2Body": "curl http://127.0.0.1:8787/healthz liefert 200 ok, wenn das lokale Gateway lauscht (ruft keinen Zielserver auf).",
    "verifyStep3Title": "magpie-rust doctor ausführen",
    "verifyStep3Body": "Prüft Port, TCP-Latenz und die Anbindung von Claude Code, Codex oder OpenCode vor dem ersten Lauf.",
    "demoTitle": "Pause & Fortsetzen in der echten Oberfläche",
    "demoBadge": "INTERAKTIVE DEMO · NUR SIMULIERT · KEINE LOKALE VERBINDUNG",
    "demoLead": "Teste unten die echte Companion-Oberfläche von Magpie-Rust. Alle Zustände sind rein im Browser simuliert — keine Verbindung zu deinem Gerät, keine Netzwerkanfragen.",
    "demoTag": "DEMO",
    "simLabel": "GATEWAY · LAN (SIMULIERT)",
    "simRoute": "Letztes Ziel",
    "simGate": "Gate-Datei",
    "simRecent": "Letzte Anfragen",
    "simBlocked": "Pausen-Blockierungen",
    "demoPause": "Pausieren",
    "demoResume": "Fortsetzen",
    "demoSend": "Beispielanfrage senden",
    "demoSimError": "Steuerfehler simulieren",
    "demoRecover": "Gate auf active 0 setzen",
    "simLogTitle": "Simuliertes Gateway-Ergebnis",
    "simLogBadge": "127.0.0.1:8787 (Mock)",
    "simFootnote": "Reales Verhalten: Pause lässt laufende Anfragen fertig werden und blockiert neue lokal mit HTTP 503. Fortsetzen stellt die Weiterleitung sofort her.",
    "simStateActive": "Verbunden",
    "simStatePaused": "Pausiert",
    "simStateError": "Steuerung unbestätigt",
    "simErrMsg": "HTTP 503 Steuerung unbestätigt — Gate-Datei fehlt oder ist fehlerhaft. Stoppe auf dem Host companion.py, setze magpie-rust.gate auf \"active 0\" und starte neu.",
    "simLogInit1": "weitergeleitet → mock.local (simuliert)",
    "simLogInit2": "laufende Anfrage zugelassen (simuliert)",
    "simLogPauseInflight": "Pausiert: laufende Anfrage beendet (200 OK)",
    "simLogPauseBlock": "gateway_paused — lokal blockiert, Ziel nicht aufgerufen",
    "simLogResume": "Fortgesetzt: Weiterleitung wieder aktiv",
    "simLogForward": "weitergeleitet → mock.local",
    "simLogError": "Steuerung unbestätigt — --control-dir / magpie-rust.gate prüfen",
    "simLogRecovered": "Wiederhergestellt: Gate auf active 0 gesetzt"
  },
  "fr": {
    "navStart": "Démarrer",
    "navDemo": "Démo",
    "tabPhone": "Mobile · Associer",
    "tabDesktop": "Ordinateur · Installer",
    "phoneTitle": "Associer à votre passerelle installée",
    "phoneSub": "La passerelle reste sur 127.0.0.1. Associez ce téléphone sur votre réseau local de confiance avec trois prérequis réels.",
    "phoneBadge": "PWA · HTTPS LAN",
    "phoneStep1Title": "HTTPS de confiance en LAN",
    "phoneStep1Body": "Lancez companion.py sur le même ordinateur en HTTPS (:9443) avec un certificat approuvé par ce téléphone et votre IP privée dans le SAN.",
    "phoneStep2Title": "Lien ou QR à usage unique",
    "phoneStep2Body": "Scannez le QR du terminal sous 120 s (ou collez le lien HTTPS une fois). Aucune clé API n’y figure ; une session HttpOnly de 24 h est créée.",
    "phoneStep3Title": "Commandes optionnelles",
    "phoneStep3Body": "Lecture seule par défaut. Pour mettre en pause ou reprendre depuis le mobile, lancez passerelle et companion avec le même --control-dir.",
    "troubleTitle": "Échec d’association ou de commande ? Choisissez le symptôme :",
    "troubleExpiredBtn": "QR expiré / Réassocier",
    "troubleCertBtn": "HTTPS / Certificat bloqué",
    "troubleControlBtn": "Pas de Pause / Non confirmé",
    "troubleExpiredHead": "Lien à usage unique expiré ou déjà consommé",
    "troubleExpiredBody": "Chaque QR n’est valable qu’une fois pendant 120 secondes. Relancez companion.py sur l’ordinateur pour un nouveau QR sans l’ouvrir d’abord ailleurs.",
    "troubleCertHead": "Certificat non approuvé ou IP LAN différente",
    "troubleCertBody": "Le téléphone doit approuver l’autorité de certification et le SAN doit inclure l’IPv4 privée (RFC 1918). Vérifiez le réseau local puis réessayez.",
    "troubleControlHead": "Mode lecture seule ou fichier de contrôle non confirmé",
    "troubleControlBody": "Les boutons restent masqués sans --control-dir partagé. En cas de 503 non confirmé, arrêtez companion.py, réinitialisez magpie-rust.gate à \"active 0\" et redémarrez.",
    "noPcTitle": "Pas encore d’ordinateur avec Magpie-Rust ?",
    "noPcBody": "Essayez dès maintenant la démo sécurisée Pause et Reprise ci-dessous, ou copiez le lien de téléchargement pour macOS, Windows ou Linux.",
    "tryDemoCta": "Essayer la démo Pause & Reprise",
    "copyReleaseLink": "Copier le lien ordinateur",
    "copiedLink": "✓ Lien copié",
    "seeDesktopSteps": "Voir les étapes ordinateur",
    "androidTestBadge": "APK Android · Signature officielle hors ligne",
    "androidTestNote": "APK signé hors ligne avec la clé officielle (hors boutique). Vérifiez son .sha256 et l’empreinte du certificat avant installation, ou utilisez la PWA LAN.",
    "androidTestLink": "Télécharger l’APK Android ↗",
    "desktopStartTitle": "Installez pour votre système puis vérifiez l’exécution",
    "desktopStartSub": "Choisissez votre système pour télécharger Magpie-Rust Desktop v0.12.2 ou la CLI. Vérifiez la passerelle en local avant de connecter vos clients.",
    "osDownloadMac": "Télécharger pour macOS arm64 (.dmg)",
    "osDownloadWin": "Télécharger pour Windows x64 (.msi)",
    "osDownloadLinux": "Télécharger pour Linux x64 (.AppImage)",
    "osMetaMac": "Installateur v0.12.2 non signé · Vérifiez SHA256SUMS.txt · CLI aussi disponible via install.sh.",
    "osMetaWin": "Installateur v0.12.2 non signé (.exe et CLI .zip sur Releases) · Vérifiez avec Get-FileHash.",
    "osMetaLinux": "AppImage v0.12.2 non signé (.deb et CLI .tar.gz sur Releases) · Vérifiez SHA256SUMS.txt.",
    "osDetected": "Recommandé pour votre système",
    "verifyStep1Title": "Fenêtre et zone de notification",
    "verifyStep1Body": "Après ouverture, vérifiez que le bandeau indique Running on 127.0.0.1:8787. Fermer la fenêtre laisse le menu actif.",
    "verifyStep2Title": "Vérifier /healthz",
    "verifyStep2Body": "curl http://127.0.0.1:8787/healthz renvoie 200 ok si la passerelle écoute en local (sans contacter le serveur cible).",
    "verifyStep3Title": "Lancer magpie-rust doctor",
    "verifyStep3Body": "Contrôle le port, la latence TCP et le câblage de Claude Code, Codex ou OpenCode avant vos tâches.",
    "demoTitle": "Tester Pause & Reprise sur l’interface réelle",
    "demoBadge": "DÉMO INTERACTIVE · SIMULATION LOCALE · AUCUNE CONNEXION",
    "demoLead": "Essayez ci-dessous la véritable interface Magpie-Rust Companion. Tout l’état est simulé dans cette page : aucune connexion à votre ordinateur ni requête réseau.",
    "demoTag": "DÉMO",
    "simLabel": "PASSERELLE · LAN (SIMULÉ)",
    "simRoute": "Dernier serveur cible",
    "simGate": "Fichier de contrôle",
    "simRecent": "Requêtes récentes",
    "simBlocked": "Blocages en pause",
    "demoPause": "Pause",
    "demoResume": "Reprendre",
    "demoSend": "Envoyer une requête test",
    "demoSimError": "Simuler une erreur",
    "demoRecover": "Réinitialiser à active 0",
    "simLogTitle": "Résultat simulé de la passerelle",
    "simLogBadge": "127.0.0.1:8787 (simulé)",
    "simFootnote": "Comportement réel : Pause laisse finir les requêtes en cours et bloque localement les nouvelles avec HTTP 503. Reprendre rétablit immédiatement le transfert.",
    "simStateActive": "Connecté",
    "simStatePaused": "En pause",
    "simStateError": "Action non confirmée",
    "simErrMsg": "HTTP 503 Action non confirmée — fichier de contrôle absent ou invalide. Sur un hôte réel, arrêtez companion.py, remettez magpie-rust.gate à \"active 0\" et redémarrez.",
    "simLogInit1": "transféré → mock.local (simulé)",
    "simLogInit2": "requête en cours admise (simulé)",
    "simLogPauseInflight": "Pause activée : requête en cours terminée (200 OK)",
    "simLogPauseBlock": "gateway_paused — bloqué en local, cible non appelée",
    "simLogResume": "Reprise activée : transfert rétabli",
    "simLogForward": "transféré → mock.local",
    "simLogError": "Action non confirmée — vérifiez --control-dir / magpie-rust.gate",
    "simLogRecovered": "Rétabli : fichier remis à active 0"
  }
};

const showcaseStrings = {
  "en": {
    "statsNote": "v0.5.0 local mock ↗",
    "pillBridge": "OpenAI ↔ Anthropic bidirectional bridges",
    "pillBudget": "Per-task budgets & anti-loop blocking",
    "pillFailover": "Safe idempotent 503 failover",
    "pillWiring": "1-click reversible wiring (.magpie-rust.bak)",
    "pillControl": "Desktop tray + phone remote pause",
    "compareTitle": "How Magpie-Rust compares",
    "cmpDim": "Capability",
    "cmpManual": "Manual 3-client configs",
    "cmpHeavy": "Heavy proxy / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust (local Rust gateway)",
    "cmpRow1Dim": "Footprint & binary",
    "cmpRow1Manual": "None (3 separate config files)",
    "cmpRow1Heavy": "Full-featured proxy stack (catalog, plugins / MCP Hub)",
    "cmpRow1Magpie-Rust": "Single Rust binary (6.7 MiB, 4.6 MiB idle RAM, +61–91 µs p50 mock)",
    "cmpRow2Dim": "Model catalog drift",
    "cmpRow2Manual": "Managed per client",
    "cmpRow2Heavy": "Separate model catalog / classifier can drift",
    "cmpRow2Magpie-Rust": "Zero drift — forwards upstream model IDs & /v1/models unchanged",
    "cmpRow3Dim": "OpenAI ↔ Anthropic bridge",
    "cmpRow3Manual": "None (locked to native API)",
    "cmpRow3Heavy": "Catalog-driven multi-provider translation",
    "cmpRow3Magpie-Rust": "Bidirectional Messages ↔ Chat & stateless Responses → Messages (fail-closed, isolated keys)",
    "cmpRow4Dim": "Task budgets & anti-loop",
    "cmpRow4Manual": "None (loops hit upstream directly)",
    "cmpRow4Heavy": "Depends on proxy plugins or extra setup",
    "cmpRow4Magpie-Rust": "Built-in request/task caps + duplicate-window blocker (HTTP 400)",
    "cmpRow5Dim": "Reversible .magpie-rust.bak wiring",
    "cmpRow5Manual": "Hand-edit 3 files; easy to lose settings",
    "cmpRow5Heavy": "Manual or proxy-specific client setup",
    "cmpRow5Magpie-Rust": "1-click connect/disconnect with .magpie-rust.bak backup & byte-exact restore",
    "cmpRow6Dim": "Tray & remote kill-switch",
    "cmpRow6Manual": "Stop CLI processes manually",
    "cmpRow6Heavy": "Web dashboard / proxy UI",
    "cmpRow6Magpie-Rust": "Tauri 2 Desktop + tray + LAN HTTPS PWA & signed Android APK pause",
    "bridgeTitle": "OpenAI ↔ Anthropic & safe 503 failover",
    "bridgeDesc": "Same-protocol routes pass through unchanged. Explicit /bridge/v1/* routes translate Messages ↔ Chat and stateless Responses → Messages with credential isolation and idempotency-gated 503 failover.",
    "cliKeyOnly": "unset (CLI/env only)",
    "archGateway": "Magpie-Rust (127.0.0.1:8787 · Budgets + Anti-loop + OpenAI ↔ Anthropic)",
    "archUpstream": "Primary / Backup Upstream APIs",
    "archControl": "Desktop Tray / Android Companion (LAN HTTPS)",
    "archGate": "Pause / Resume Gate (magpie-rust.gate · HTTP 503)"
  },
  "zh-CN": {
    "statsNote": "v0.5.0 本机 mock 实测 ↗",
    "pillBridge": "OpenAI ↔ Anthropic 双向协议转换",
    "pillBudget": "按任务预算与死循环重复拦截",
    "pillFailover": "安全幂等 503 自动故障转移",
    "pillWiring": "一键无损接线/还原（.magpie-rust.bak）",
    "pillControl": "桌面托盘 + 手机远程一键熔断",
    "compareTitle": "横向对比",
    "cmpDim": "对比维度",
    "cmpManual": "手动分别改三套客户端配置",
    "cmpHeavy": "重型代理 / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust（本地 Rust 网关）",
    "cmpRow1Dim": "体积与单二进制",
    "cmpRow1Manual": "无额外程序（散落 3 份配置）",
    "cmpRow1Heavy": "多功能代理栈（模型目录、插件 / MCP Hub 等）",
    "cmpRow1Magpie-Rust": "单 Rust 二进制（6.7 MiB，空闲 4.6 MiB RAM，+61–91 µs p50 mock）",
    "cmpRow2Dim": "零模型清单漂移",
    "cmpRow2Manual": "各客户端自行管理",
    "cmpRow2Heavy": "需维护独立模型目录或分类器，易失步",
    "cmpRow2Magpie-Rust": "零漂移 — 原样透传上游模型 ID 与 /v1/models",
    "cmpRow3Dim": "OpenAI ↔ Anthropic 双向桥接",
    "cmpRow3Manual": "不支持（各客户端绑定原生 API）",
    "cmpRow3Heavy": "基于目录的多厂商路由与转换",
    "cmpRow3Magpie-Rust": "无状态双向 Messages ↔ Chat 及 Responses → Messages（fail-closed，密钥隔离）",
    "cmpRow4Dim": "任务预算与防循环",
    "cmpRow4Manual": "无（死循环直接打向上游）",
    "cmpRow4Heavy": "取决于代理插件或额外配置",
    "cmpRow4Magpie-Rust": "内置单请求/任务上限 + 重复窗口拦截（HTTP 400）",
    "cmpRow5Dim": "可逆 .magpie-rust.bak 接线",
    "cmpRow5Manual": "手改 3 份文件，易覆盖原设置",
    "cmpRow5Heavy": "需手动或按代理说明逐个配置",
    "cmpRow5Magpie-Rust": "一键 connect/disconnect，自动 .magpie-rust.bak 备份与逐字节还原",
    "cmpRow6Dim": "桌面托盘 + Android 远程熔断",
    "cmpRow6Manual": "手动终止终端进程",
    "cmpRow6Heavy": "Web 控制台 / 代理面板",
    "cmpRow6Magpie-Rust": "Tauri 2 桌面端 + 托盘 + 局域网 HTTPS PWA 与正式签名 Android APK 暂停",
    "bridgeTitle": "OpenAI ↔ Anthropic 双向转换与 503 安全切换",
    "bridgeDesc": "同协议路径原样透传；显式 /bridge/v1/* 支持 Messages ↔ Chat 及无状态 Responses → Messages，严格隔离厂商密钥，并支持幂等门控的 503 自动切换。",
    "cliKeyOnly": "未设置（仅限 CLI/环境变量）",
    "archGateway": "Magpie-Rust 本地网关（127.0.0.1:8787 · 预算限流 + 重复拦截 + 双向协议转换）",
    "archUpstream": "主 / 备上游 API",
    "archControl": "桌面托盘 / Android 手机（局域网 HTTPS）",
    "archGate": "暂停 / 恢复门控（magpie-rust.gate · HTTP 503）"
  },
  "zh-TW": {
    "statsNote": "v0.5.0 本機 mock 實測 ↗",
    "pillBridge": "OpenAI ↔ Anthropic 雙向協定轉換",
    "pillBudget": "依任務預算與死迴圈重複攔截",
    "pillFailover": "安全冪等 503 自動容錯移轉",
    "pillWiring": "一鍵無損接線／還原（.magpie-rust.bak）",
    "pillControl": "桌面系統匣 + 手機遠端一鍵熔斷",
    "compareTitle": "橫向對比",
    "cmpDim": "對比維度",
    "cmpManual": "手動分別改三套用戶端設定",
    "cmpHeavy": "重型代理 / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust（本機 Rust 閘道）",
    "cmpRow1Dim": "體積與單一執行檔",
    "cmpRow1Manual": "無額外程式（散落 3 份設定）",
    "cmpRow1Heavy": "多功能代理堆疊（模型目錄、外掛 / MCP Hub 等）",
    "cmpRow1Magpie-Rust": "單一 Rust 執行檔（6.7 MiB，閒置 4.6 MiB RAM，+61–91 µs p50 mock）",
    "cmpRow2Dim": "零模型清單漂移",
    "cmpRow2Manual": "各用戶端自行維護",
    "cmpRow2Heavy": "需維護獨立模型目錄或分類器，容易失步",
    "cmpRow2Magpie-Rust": "零漂移 — 原樣轉送上游模型 ID 與 /v1/models",
    "cmpRow3Dim": "OpenAI ↔ Anthropic 雙向橋接",
    "cmpRow3Manual": "不支援（用戶端綁定各自原生 API）",
    "cmpRow3Heavy": "基於目錄的多廠商路由與轉換",
    "cmpRow3Magpie-Rust": "無狀態雙向 Messages ↔ Chat 與 Responses → Messages（fail-closed，金鑰隔離）",
    "cmpRow4Dim": "任務預算與防迴圈",
    "cmpRow4Manual": "無（死迴圈直接打向上游）",
    "cmpRow4Heavy": "視代理外掛或額外設定而定",
    "cmpRow4Magpie-Rust": "內建單請求／任務上限 + 重複視窗攔截（HTTP 400）",
    "cmpRow5Dim": "可逆 .magpie-rust.bak 接線",
    "cmpRow5Manual": "手改 3 份檔案，易遺失原設定",
    "cmpRow5Heavy": "需手動或依代理說明逐一設定",
    "cmpRow5Magpie-Rust": "一鍵 connect/disconnect，自動 .magpie-rust.bak 備份與逐位元組還原",
    "cmpRow6Dim": "系統匣 + Android 遠端熔斷",
    "cmpRow6Manual": "手動中止終端機程序",
    "cmpRow6Heavy": "Web 控制台／代理面板",
    "cmpRow6Magpie-Rust": "Tauri 2 桌面端 + 系統匣 + 區網 HTTPS PWA 與正式簽署 Android APK 暫停",
    "bridgeTitle": "OpenAI ↔ Anthropic 雙向轉換與 503 安全切換",
    "bridgeDesc": "同協定路徑原樣透傳；明確 /bridge/v1/* 支援 Messages ↔ Chat 與無狀態 Responses → Messages，嚴格隔離廠商金鑰，並支援冪等閘控的 503 切換。",
    "cliKeyOnly": "未設定（僅限 CLI/環境變數）",
    "archGateway": "Magpie-Rust 本機閘道（127.0.0.1:8787 · 預算限流 + 重複攔截 + 雙向協定轉換）",
    "archUpstream": "主 / 備上游 API",
    "archControl": "桌面系統匣 / Android 手機（區網 HTTPS）",
    "archGate": "暫停 / 恢復閘控（magpie-rust.gate · HTTP 503）"
  },
  "ja": {
    "statsNote": "v0.5.0 ローカル mock 実測 ↗",
    "pillBridge": "OpenAI ↔ Anthropic 双方向プロトコル変換",
    "pillBudget": "タスク別上限＆無限ループ遮断",
    "pillFailover": "安全な冪等 503 自動切替",
    "pillWiring": "ワンクリック可逆接続（.magpie-rust.bak）",
    "pillControl": "デスクトップトレイ＋スマホ遠隔遮断",
    "compareTitle": "比較表",
    "cmpDim": "比較項目",
    "cmpManual": "3 クライアント設定を手動編集",
    "cmpHeavy": "重量級プロキシ / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust（ローカル Rust ゲートウェイ）",
    "cmpRow1Dim": "サイズ・単一バイナリ",
    "cmpRow1Manual": "なし（設定ファイル 3 箇所が分散）",
    "cmpRow1Heavy": "多機能プロキシ基盤（カタログ・プラグイン / MCP Hub）",
    "cmpRow1Magpie-Rust": "単一 Rust バイナリ（6.7 MiB・待機 4.6 MiB RAM・+61–91 µs p50 mock）",
    "cmpRow2Dim": "モデル一覧ドリフトゼロ",
    "cmpRow2Manual": "クライアントごとに個別管理",
    "cmpRow2Heavy": "独自モデルカタログ／分類器が古くなる可能性",
    "cmpRow2Magpie-Rust": "ドリフトゼロ — 上流モデル ID と /v1/models をそのまま転送",
    "cmpRow3Dim": "OpenAI ↔ Anthropic 双方向変換",
    "cmpRow3Manual": "非対応（各クライアント固有 API に固定）",
    "cmpRow3Heavy": "カタログ経由のマルチプロバイダー変換",
    "cmpRow3Magpie-Rust": "ステートレス双方向 Messages ↔ Chat ＆ Responses → Messages（fail-closed・キー分離）",
    "cmpRow4Dim": "タスク上限＆ループ遮断",
    "cmpRow4Manual": "なし（暴走ループが直接上流へ到達）",
    "cmpRow4Heavy": "プロキシプラグインや追加設定に依存",
    "cmpRow4Magpie-Rust": "単発／タスク別上限＋重複ウィンドウ遮断を標準搭載（HTTP 400）",
    "cmpRow5Dim": "可逆 .magpie-rust.bak 接続",
    "cmpRow5Manual": "3 ファイルを手編集、設定紛失リスクあり",
    "cmpRow5Heavy": "手動またはプロキシ固有のクライアント設定",
    "cmpRow5Magpie-Rust": "ワンクリック connect/disconnect（.magpie-rust.bak 退避＆バイト単位復元）",
    "cmpRow6Dim": "トレイ＆Android 遠隔遮断",
    "cmpRow6Manual": "CLI プロセスを手動終了",
    "cmpRow6Heavy": "Web UI / プロキシ管理画面",
    "cmpRow6Magpie-Rust": "Tauri 2 デスクトップ＋トレイ＋LAN HTTPS PWA ＆正式署名 Android APK 停止",
    "bridgeTitle": "OpenAI ↔ Anthropic 変換＆安全な 503 切替",
    "bridgeDesc": "同一プロトコル経路は透過転送。明示的な /bridge/v1/* で Messages ↔ Chat とステートレス Responses → Messages をキー分離・冪等 503 切替付きで提供します。",
    "cliKeyOnly": "未設定（CLI／環境変数のみ）",
    "archGateway": "Magpie-Rust ローカルゲートウェイ（127.0.0.1:8787 · 上限＋重複遮断＋双方向変換）",
    "archUpstream": "主 / バックアップ上流 API",
    "archControl": "デスクトップトレイ / Android 伴侶（LAN HTTPS）",
    "archGate": "一時停止 / 再開ゲート（magpie-rust.gate · HTTP 503）"
  },
  "ko": {
    "statsNote": "v0.5.0 로컬 mock 실측 ↗",
    "pillBridge": "OpenAI ↔ Anthropic 양방향 프로토콜 변환",
    "pillBudget": "작업별 예산 및 무한 루프 차단",
    "pillFailover": "안전한 멱등 503 자동 장애 조치",
    "pillWiring": "원클릭 복원 연결 (.magpie-rust.bak)",
    "pillControl": "데스크톱 트레이 + 모바일 원격 일시정지",
    "compareTitle": "한눈에 비교하기",
    "cmpDim": "비교 항목",
    "cmpManual": "3개 클라이언트 설정 수동 편집",
    "cmpHeavy": "무거운 프록시 / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust (로컬 Rust 게이트웨이)",
    "cmpRow1Dim": "크기 및 단일 바이너리",
    "cmpRow1Manual": "없음 (설정 파일 3곳 분산)",
    "cmpRow1Heavy": "다기능 프록시 스택 (카탈로그, 플러그인 / MCP Hub)",
    "cmpRow1Magpie-Rust": "단일 Rust 바이너리 (6.7 MiB, 유휴 4.6 MiB RAM, +61–91 µs p50 mock)",
    "cmpRow2Dim": "모델 목록 드리프트 제로",
    "cmpRow2Manual": "클라이언트별 개별 관리",
    "cmpRow2Heavy": "별도 모델 카탈로그/분류기 동기화 지연 가능",
    "cmpRow2Magpie-Rust": "드리프트 제로 — 업스트림 모델 ID와 /v1/models 원형 전달",
    "cmpRow3Dim": "OpenAI ↔ Anthropic 양방향 브리지",
    "cmpRow3Manual": "미지원 (각 클라이언트 고유 API 고정)",
    "cmpRow3Heavy": "카탈로그 기반 다중 공급자 변환",
    "cmpRow3Magpie-Rust": "무상태 양방향 Messages ↔ Chat 및 Responses → Messages (fail-closed, 키 격리)",
    "cmpRow4Dim": "작업별 예산 및 루프 차단",
    "cmpRow4Manual": "없음 (루프가 업스트림 직접 호출)",
    "cmpRow4Heavy": "프록시 플러그인 또는 별도 설정 의존",
    "cmpRow4Magpie-Rust": "요청/작업별 한도 + 중복 창 차단 기본 내장 (HTTP 400)",
    "cmpRow5Dim": "복원 가능한 .magpie-rust.bak 연결",
    "cmpRow5Manual": "3개 파일 수동 편집, 설정 분실 위험",
    "cmpRow5Heavy": "수동 또는 프록시 전용 클라이언트 설정",
    "cmpRow5Magpie-Rust": "원클릭 connect/disconnect (.magpie-rust.bak 백업 및 바이트 단위 복원)",
    "cmpRow6Dim": "트레이 + Android 원격 차단",
    "cmpRow6Manual": "CLI 프로세스 수동 종료",
    "cmpRow6Heavy": "웹 대시보드 / 프록시 UI",
    "cmpRow6Magpie-Rust": "Tauri 2 데스크톱 + 트레이 + LAN HTTPS PWA 및 정식 서명 Android APK 일시정지",
    "bridgeTitle": "OpenAI ↔ Anthropic 변환 및 안전한 503 전환",
    "bridgeDesc": "동일 프로토콜은 원본 통과. 명시적 /bridge/v1/* 경로가 키 격리 및 멱등성 기반 503 장애 조치와 함께 Messages ↔ Chat 및 무상태 Responses → Messages를 변환합니다.",
    "cliKeyOnly": "미설정 (CLI/환경 변수 전용)",
    "archGateway": "Magpie-Rust 로컬 게이트웨이 (127.0.0.1:8787 · 예산 + 중복 차단 + 양방향 변환)",
    "archUpstream": "주 / 백업 업스트림 API",
    "archControl": "데스크톱 트레이 / Android 컴패니언 (LAN HTTPS)",
    "archGate": "일시정지 / 재개 게이트 (magpie-rust.gate · HTTP 503)"
  },
  "es": {
    "statsNote": "mock local v0.5.0 ↗",
    "pillBridge": "Puentes bidireccionales OpenAI ↔ Anthropic",
    "pillBudget": "Presupuestos por tarea y anti-bucles",
    "pillFailover": "Conmutación 503 segura e idempotente",
    "pillWiring": "Conexión reversible en 1 clic (.magpie-rust.bak)",
    "pillControl": "Bandeja de escritorio + pausa móvil remota",
    "compareTitle": "Comparativa rápida",
    "cmpDim": "Capacidad",
    "cmpManual": "Editar 3 configs a mano",
    "cmpHeavy": "Proxy pesado / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust (pasarela local Rust)",
    "cmpRow1Dim": "Tamaño y binario único",
    "cmpRow1Manual": "Ninguno (3 archivos separados)",
    "cmpRow1Heavy": "Pila proxy completa (catálogo, plugins / MCP Hub)",
    "cmpRow1Magpie-Rust": "Binario único Rust (6.7 MiB, 4.6 MiB RAM reposo, +61–91 µs p50 mock)",
    "cmpRow2Dim": "Sin desfase de catálogo",
    "cmpRow2Manual": "Gestionado por cada cliente",
    "cmpRow2Heavy": "Catálogo o clasificador aparte puede desfasarse",
    "cmpRow2Magpie-Rust": "Cero desfase — reenvía IDs de modelo y /v1/models sin cambios",
    "cmpRow3Dim": "Puente OpenAI ↔ Anthropic",
    "cmpRow3Manual": "No disponible (cada cliente en su API)",
    "cmpRow3Heavy": "Traducción multiproveedor basada en catálogo",
    "cmpRow3Magpie-Rust": "Bidireccional Messages ↔ Chat y Responses sin estado → Messages (fail-closed, claves aisladas)",
    "cmpRow4Dim": "Presupuestos y anti-bucles",
    "cmpRow4Manual": "Ninguno (los bucles llegan al destino)",
    "cmpRow4Heavy": "Depende de plugins o configuración extra",
    "cmpRow4Magpie-Rust": "Límites por solicitud/tarea + bloqueo de duplicados integrados (HTTP 400)",
    "cmpRow5Dim": "Cableado .magpie-rust.bak reversible",
    "cmpRow5Manual": "Editar 3 archivos; fácil perder ajustes",
    "cmpRow5Heavy": "Configuración manual o específica del proxy",
    "cmpRow5Magpie-Rust": "connect/disconnect en 1 clic con copia .magpie-rust.bak y restauración exacta",
    "cmpRow6Dim": "Bandeja y corte remoto Android",
    "cmpRow6Manual": "Detener procesos CLI manualmente",
    "cmpRow6Heavy": "Panel web / interfaz del proxy",
    "cmpRow6Magpie-Rust": "Tauri 2 Desktop + bandeja + PWA HTTPS LAN y APK Android firmado",
    "bridgeTitle": "Puentes OpenAI ↔ Anthropic y conmutación 503 segura",
    "bridgeDesc": "Las rutas del mismo protocolo pasan intactas. /bridge/v1/* traduce Messages ↔ Chat y Responses sin estado → Messages con claves aisladas y conmutación 503 condicionada por idempotencia.",
    "cliKeyOnly": "sin definir (solo CLI/entorno)",
    "archGateway": "Magpie-Rust (127.0.0.1:8787 · Presupuestos + Anti-bucles + OpenAI ↔ Anthropic)",
    "archUpstream": "APIs principal y de respaldo",
    "archControl": "Bandeja de escritorio / Android Companion (HTTPS LAN)",
    "archGate": "Compuerta Pausa / Reanudar (magpie-rust.gate · HTTP 503)"
  },
  "de": {
    "statsNote": "v0.5.0 lokaler Mock ↗",
    "pillBridge": "Bidirektionale OpenAI ↔ Anthropic-Bridges",
    "pillBudget": "Aufgaben-Budgets & Schleifenschutz",
    "pillFailover": "Sicheres idempotentes 503-Failover",
    "pillWiring": "1-Klick-Anbindung & Rückbau (.magpie-rust.bak)",
    "pillControl": "Desktop-Tray + mobiler Remote-Not-Aus",
    "compareTitle": "Kompakter Vergleich",
    "cmpDim": "Kriterium",
    "cmpManual": "3 Client-Konfigs manuell",
    "cmpHeavy": "Schwerer Proxy / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust (lokales Rust-Gateway)",
    "cmpRow1Dim": "Größe & Einzelbinary",
    "cmpRow1Manual": "Keine (3 getrennte Konfigdateien)",
    "cmpRow1Heavy": "Umfangreicher Proxy-Stack (Katalog, Plugins / MCP Hub)",
    "cmpRow1Magpie-Rust": "Einzelnes Rust-Binary (6.7 MiB, 4.6 MiB Leerlauf-RAM, +61–91 µs p50 Mock)",
    "cmpRow2Dim": "Kein Modellkatalog-Drift",
    "cmpRow2Manual": "Pro Client einzeln verwaltet",
    "cmpRow2Heavy": "Eigener Modellkatalog / Klassifizierer kann veralten",
    "cmpRow2Magpie-Rust": "Kein Drift — leitet Modell-IDs & /v1/models unverändert weiter",
    "cmpRow3Dim": "OpenAI ↔ Anthropic-Bridge",
    "cmpRow3Manual": "Keine (jeder Client an eigene API gebunden)",
    "cmpRow3Heavy": "Katalogbasierte Multi-Provider-Übersetzung",
    "cmpRow3Magpie-Rust": "Bidirektionales Messages ↔ Chat & zustandsloses Responses → Messages (fail-closed, isolierte Schlüssel)",
    "cmpRow4Dim": "Aufgaben-Budgets & Anti-Loop",
    "cmpRow4Manual": "Keine (Schleifen treffen direkt den Upstream)",
    "cmpRow4Heavy": "Abhängig von Proxy-Plugins oder Zusatzkonfig",
    "cmpRow4Magpie-Rust": "Integrierte Anfrage-/Aufgabenlimits + Duplikatfenster-Blocker (HTTP 400)",
    "cmpRow5Dim": "Reversible .magpie-rust.bak-Anbindung",
    "cmpRow5Manual": "3 Dateien von Hand ändern; Einstellungen leicht verloren",
    "cmpRow5Heavy": "Manuelle oder proxy-spezifische Einrichtung",
    "cmpRow5Magpie-Rust": "1-Klick connect/disconnect mit .magpie-rust.bak-Backup & bytegenauer Wiederherstellung",
    "cmpRow6Dim": "Tray & Android-Remote-Not-Aus",
    "cmpRow6Manual": "CLI-Prozesse manuell stoppen",
    "cmpRow6Heavy": "Web-Dashboard / Proxy-UI",
    "cmpRow6Magpie-Rust": "Tauri-2-Desktop + Tray + LAN-HTTPS-PWA & signiertes Android-APK",
    "bridgeTitle": "OpenAI ↔ Anthropic & sicheres 503-Failover",
    "bridgeDesc": "Gleichprotokoll-Pfade laufen unverändert durch. Explizite /bridge/v1/*-Routen übersetzen Messages ↔ Chat und zustandsloses Responses → Messages mit Schlüsselisolierung und idempotentem 503-Failover.",
    "cliKeyOnly": "nicht gesetzt (nur CLI/Umgebung)",
    "archGateway": "Magpie-Rust (127.0.0.1:8787 · Budgets + Schleifenschutz + OpenAI ↔ Anthropic)",
    "archUpstream": "Primäre / Backup-Upstream-APIs",
    "archControl": "Desktop-Tray / Android Companion (LAN-HTTPS)",
    "archGate": "Pause- / Fortsetzen-Gate (magpie-rust.gate · HTTP 503)"
  },
  "fr": {
    "statsNote": "mock local v0.5.0 ↗",
    "pillBridge": "Ponts bidirectionnels OpenAI ↔ Anthropic",
    "pillBudget": "Quotas par tâche & anti-boucles",
    "pillFailover": "Bascule 503 sûre et idempotente",
    "pillWiring": "Câblage réversible en 1 clic (.magpie-rust.bak)",
    "pillControl": "Zone de notification + pause mobile à distance",
    "compareTitle": "Comparaison synthétique",
    "cmpDim": "Critère",
    "cmpManual": "Éditer 3 configs à la main",
    "cmpHeavy": "Proxy lourd / Magpie",
    "cmpMagpie-Rust": "Magpie-Rust (passerelle locale Rust)",
    "cmpRow1Dim": "Empreinte & binaire unique",
    "cmpRow1Manual": "Aucune (3 fichiers de config séparés)",
    "cmpRow1Heavy": "Pile proxy complète (catalogue, extensions / MCP Hub)",
    "cmpRow1Magpie-Rust": "Binaire unique Rust (6.7 MiB, 4.6 MiB RAM au repos, +61–91 µs p50 mock)",
    "cmpRow2Dim": "Zéro dérive de catalogue",
    "cmpRow2Manual": "Géré client par client",
    "cmpRow2Heavy": "Catalogue ou classeur séparé susceptible de dériver",
    "cmpRow2Magpie-Rust": "Zéro dérive — transmet les IDs de modèles et /v1/models tels quels",
    "cmpRow3Dim": "Pont OpenAI ↔ Anthropic",
    "cmpRow3Manual": "Absent (chaque client figé sur son API)",
    "cmpRow3Heavy": "Traduction multi-fournisseurs par catalogue",
    "cmpRow3Magpie-Rust": "Bidirectionnel Messages ↔ Chat & Responses sans état → Messages (fail-closed, clés isolées)",
    "cmpRow4Dim": "Quotas par tâche & anti-boucles",
    "cmpRow4Manual": "Aucun (les boucles frappent le serveur cible)",
    "cmpRow4Heavy": "Dépend des extensions ou réglages du proxy",
    "cmpRow4Magpie-Rust": "Plafonds requête/tâche + blocage des doublons intégrés (HTTP 400)",
    "cmpRow5Dim": "Câblage réversible .magpie-rust.bak",
    "cmpRow5Manual": "Édition manuelle de 3 fichiers ; risque de perte",
    "cmpRow5Heavy": "Configuration manuelle ou propre au proxy",
    "cmpRow5Magpie-Rust": "connect/disconnect en 1 clic avec sauvegarde .magpie-rust.bak et restauration exacte",
    "cmpRow6Dim": "Bureau & coupe-circuit Android",
    "cmpRow6Manual": "Arrêter les processus CLI à la main",
    "cmpRow6Heavy": "Tableau de bord web / interface proxy",
    "cmpRow6Magpie-Rust": "Tauri 2 Desktop + zone de notification + PWA HTTPS LAN & APK Android signé",
    "bridgeTitle": "OpenAI ↔ Anthropic & bascule 503 sûre",
    "bridgeDesc": "Les routes de même protocole passent intactes. /bridge/v1/* traduit Messages ↔ Chat et Responses sans état → Messages avec isolation des clés et bascule 503 idempotente.",
    "cliKeyOnly": "non défini (CLI/env uniquement)",
    "archGateway": "Magpie-Rust (127.0.0.1:8787 · Quotas + Anti-boucles + OpenAI ↔ Anthropic)",
    "archUpstream": "APIs cible principale et de secours",
    "archControl": "Zone de notification / Android Companion (HTTPS LAN)",
    "archGate": "Porte Pause / Reprendre (magpie-rust.gate · HTTP 503)"
  }
};

for (const [lang, extra] of Object.entries(onboardingStrings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
for (const [lang, extra] of Object.entries(showcaseStrings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}

const heroStrings = {
  "en": {
    "cBreaker": "PHONE BREAKER", "cBreakerHint": "Press it. New requests get HTTP 503 locally; in-flight turns finish.",
    "headline": "Stop letting a looping Claude Code, Codex or OpenCode session drain your API bill. Magpie, stripped to the bone and forged in pure Rust: local blocking in microseconds, OpenAI ↔ Anthropic bridging both ways, one command to wire and restore, and a phone button that kills it on the spot.",
    "copyInstall": "Copy", "copied": "Copied", "copyPrompt": "Copy prompt",
    "chip": "Bidirectional OpenAI ↔ Anthropic bridges are here",
    "navWhy": "Why", "navDownload": "Download", "tryConsole": "Try the live console",
    "consoleTitle": "The whole gateway, in one console",
    "consoleLead": "Wire a client, flip the protocol bridge, burn a task budget, trigger a loop or hit the phone breaker. Everything runs inside this page and never touches your computer.",
    "cClients": "ONE-CLICK WIRING", "cBak": "Each connect writes a .magpie-rust.bak backup. Disconnect restores the original bytes.",
    "cBridge": "PROTOCOL BRIDGE", "cPass": "Pass-through", "cBudget": "TASK BUDGET · refactor-42",
    "cSend": "Send request", "cLoop": "Simulate loop ×4", "cPause": "Phone breaker: pause", "cResume": "Resume", "cReset": "Reset",
    "cRunning": "● Running", "cPaused": "❚❚ Paused",
    "cLogOk": "forwarded to upstream", "cLogBridged": "bridged {from} → {to}", "cLogBudget": "task_requests_exceeded · blocked locally",
    "cLogDup": "duplicate_request · loop blocked locally", "cLogPaused": "paused · blocked locally, upstream not called",
    "cLogPauseOn": "phone breaker engaged · in-flight turns finish", "cLogResume": "resumed · forwarding again",
    "cLogWire": "{client} connected · .magpie-rust.bak written", "cLogUnwire": "{client} disconnected · original bytes restored",
    "cLogNoClient": "no client connected · turn one on first", "cLogReset": "simulation reset",
    "whyTitle": "Why developers switch",
    "col1Tag": "THE PROBLEM", "col1Title": "Direct calls and heavy proxies",
    "col1a": "A looping agent bills you until someone notices", "col1b": "Each client is locked to its native API",
    "col1c": "Proxy stacks bring catalogs, plugins and services to run", "col1d": "Hand-edited client configs are easy to lose",
    "col2Tag": "ONE-CLICK GUARD", "col2Title": "Guardrails and two-way bridges",
    "col2a": "Per-task request and byte budgets (HTTP 400 names the flag to change)", "col2b": "Duplicate-window loop blocking before the upstream sees it",
    "col2c": "OpenAI ↔ Anthropic bridges, fail-closed, isolated keys", "col2d": "Tray and phone breaker pause new requests with HTTP 503",
    "col3Tag": "PURE RUST", "col3Title": "One binary, nothing lost",
    "col3a": "6.7 MiB binary, 4.6 MiB idle RAM, +61 µs JSON p50", "col3b": "Forwards upstream model IDs unchanged, no catalog drift",
    "col3c": "connect / disconnect with .magpie-rust.bak byte-exact restore", "col3d": "No telemetry. Runs on 127.0.0.1.",
    "dlTitle": "Download for every platform", "dlAndroid": "Phone breaker · signed .apk",
    "agentTitle": "Let your agent install it", "agentLead": "Paste this sentence into Claude Code, Codex or OpenCode.",
    "agentPrompt": "Install Magpie-Rust from github.com/wnzai/magpie-rust, verify the release checksum, ask me for my upstream and client, run magpie-rust init and magpie-rust up, connect the closed client, then check /healthz and magpie-rust doctor without making a paid request.",
    "startTitle": "Get running in a minute"
  },
  "zh-CN": {
    "cBreaker": "手机熔断", "cBreakerHint": "按下去。新请求在本地直接返回 HTTP 503，进行中的轮次照常完成。",
    "headline": "别再让失控的 Claude Code / Codex / OpenCode 死循环烧干你的 API 账单。我们把 Magpie 砍掉全部冗余，用纯 Rust 锻造成一把单二进制瑞士军刀：微秒级本地拦截、OpenAI ↔ Anthropic 双向无感桥接、一条命令无损接线与还原，手机一按当场熔断。",
    "copyInstall": "复制", "copied": "已复制", "copyPrompt": "复制提示词",
    "chip": "OpenAI ↔ Anthropic 双向桥接已上线",
    "navWhy": "优势", "navDownload": "下载", "tryConsole": "试用在线控制台",
    "consoleTitle": "整个网关，尽在一个控制台",
    "consoleLead": "接入客户端、切换协议桥接、耗尽任务预算、触发死循环或按下手机熔断。所有操作只在本页模拟，不会连接你的电脑。",
    "cClients": "一键接线", "cBak": "每次接入都会写入 .magpie-rust.bak 备份，断开时按原字节还原。",
    "cBridge": "协议桥接", "cPass": "原样透传", "cBudget": "任务预算 · refactor-42",
    "cSend": "发送请求", "cLoop": "模拟死循环 ×4", "cPause": "手机熔断：暂停", "cResume": "恢复", "cReset": "重置",
    "cRunning": "● 运行中", "cPaused": "❚❚ 已暂停",
    "cLogOk": "已转发到上游", "cLogBridged": "已桥接 {from} → {to}", "cLogBudget": "task_requests_exceeded · 本地拦截",
    "cLogDup": "duplicate_request · 死循环已在本地拦截", "cLogPaused": "已暂停 · 本地拦截，未调用上游",
    "cLogPauseOn": "手机熔断已生效 · 进行中的轮次继续完成", "cLogResume": "已恢复 · 重新转发",
    "cLogWire": "{client} 已接入 · 已写入 .magpie-rust.bak", "cLogUnwire": "{client} 已断开 · 已按原字节还原",
    "cLogNoClient": "没有已接入的客户端 · 请先打开一个", "cLogReset": "模拟已重置",
    "whyTitle": "开发者为什么换用它",
    "col1Tag": "痛点", "col1Title": "直连上游与重型代理",
    "col1a": "代理陷入死循环，账单一路上涨直到有人发现", "col1b": "每个客户端都锁死在自己的原生 API",
    "col1c": "重型代理要维护模型目录、插件和额外服务", "col1d": "手改三份客户端配置，很容易丢设置",
    "col2Tag": "一键防护", "col2Title": "防护栏与双向桥接",
    "col2a": "按任务限制请求数与字节数（HTTP 400 直接指出要改的参数）", "col2b": "重复窗口拦截死循环，上游根本收不到",
    "col2c": "OpenAI ↔ Anthropic 双向桥接，默认拒绝，密钥隔离", "col2d": "托盘和手机熔断以 HTTP 503 暂停新请求",
    "col3Tag": "纯 Rust", "col3Title": "单二进制，零损失",
    "col3a": "6.7 MiB 二进制，空闲内存 4.6 MiB，JSON p50 仅 +61 µs", "col3b": "原样转发上游模型 ID，没有目录漂移",
    "col3c": "connect / disconnect 配合 .magpie-rust.bak 逐字节还原", "col3d": "零遥测，只监听 127.0.0.1。",
    "dlTitle": "全平台下载", "dlAndroid": "手机熔断 · 已签名 .apk",
    "agentTitle": "让 AI Agent 替你安装", "agentLead": "把这句话粘贴给 Claude Code、Codex 或 OpenCode。",
    "agentPrompt": "从 github.com/wnzai/magpie-rust 安装 Magpie-Rust，校验发布包 checksum，问我上游地址和要接入的客户端，运行 magpie-rust init 和 magpie-rust up，接入已关闭的客户端，然后检查 /healthz 和 magpie-rust doctor，不要发出任何付费请求。",
    "startTitle": "一分钟跑起来"
  },
  "zh-TW": {
    "cBreaker": "手機熔斷", "cBreakerHint": "按下去。新請求在本機直接回傳 HTTP 503，進行中的回合照常完成。",
    "headline": "別再讓失控的 Claude Code / Codex / OpenCode 無限迴圈燒光你的 API 帳單。我們把 Magpie 砍掉所有冗餘，用純 Rust 鍛造成一把單一執行檔瑞士刀：微秒級本機攔截、OpenAI ↔ Anthropic 雙向無感橋接、一條指令無損接線與還原，手機一按當場熔斷。",
    "copyInstall": "複製", "copied": "已複製", "copyPrompt": "複製提示詞",
    "chip": "OpenAI ↔ Anthropic 雙向橋接已上線",
    "navWhy": "優勢", "navDownload": "下載", "tryConsole": "試用線上控制台",
    "consoleTitle": "整個閘道，盡在一個控制台",
    "consoleLead": "接入用戶端、切換協定橋接、耗盡任務預算、觸發無限迴圈或按下手機熔斷。所有操作只在本頁模擬，不會連到你的電腦。",
    "cClients": "一鍵接線", "cBak": "每次接入都會寫入 .magpie-rust.bak 備份，中斷時按原位元組還原。",
    "cBridge": "協定橋接", "cPass": "原樣轉送", "cBudget": "任務預算 · refactor-42",
    "cSend": "送出請求", "cLoop": "模擬無限迴圈 ×4", "cPause": "手機熔斷：暫停", "cResume": "恢復", "cReset": "重設",
    "cRunning": "● 執行中", "cPaused": "❚❚ 已暫停",
    "cLogOk": "已轉送到上游", "cLogBridged": "已橋接 {from} → {to}", "cLogBudget": "task_requests_exceeded · 本機攔截",
    "cLogDup": "duplicate_request · 迴圈已在本機攔截", "cLogPaused": "已暫停 · 本機攔截，未呼叫上游",
    "cLogPauseOn": "手機熔斷已生效 · 進行中的回合繼續完成", "cLogResume": "已恢復 · 重新轉送",
    "cLogWire": "{client} 已接入 · 已寫入 .magpie-rust.bak", "cLogUnwire": "{client} 已中斷 · 已按原位元組還原",
    "cLogNoClient": "沒有已接入的用戶端 · 請先開啟一個", "cLogReset": "模擬已重設",
    "whyTitle": "開發者為什麼換用它",
    "col1Tag": "痛點", "col1Title": "直連上游與重型代理",
    "col1a": "代理陷入迴圈，帳單一路上漲直到有人發現", "col1b": "每個用戶端都鎖死在自己的原生 API",
    "col1c": "重型代理要維護模型目錄、外掛與額外服務", "col1d": "手改三份用戶端設定，很容易遺失",
    "col2Tag": "一鍵防護", "col2Title": "防護欄與雙向橋接",
    "col2a": "依任務限制請求數與位元組（HTTP 400 直接指出要改的參數）", "col2b": "重複時間窗攔截迴圈，上游完全收不到",
    "col2c": "OpenAI ↔ Anthropic 雙向橋接，預設拒絕，金鑰隔離", "col2d": "系統匣和手機熔斷以 HTTP 503 暫停新請求",
    "col3Tag": "純 Rust", "col3Title": "單一執行檔，零損失",
    "col3a": "6.7 MiB 執行檔，閒置記憶體 4.6 MiB，JSON p50 僅 +61 µs", "col3b": "原樣轉送上游模型 ID，沒有目錄漂移",
    "col3c": "connect / disconnect 搭配 .magpie-rust.bak 逐位元組還原", "col3d": "零遙測，只監聽 127.0.0.1。",
    "dlTitle": "全平台下載", "dlAndroid": "手機熔斷 · 已簽署 .apk",
    "agentTitle": "讓 AI Agent 替你安裝", "agentLead": "把這句話貼給 Claude Code、Codex 或 OpenCode。",
    "agentPrompt": "從 github.com/wnzai/magpie-rust 安裝 Magpie-Rust，驗證發行檔 checksum，問我上游位址和要接入的用戶端，執行 magpie-rust init 與 magpie-rust up，接入已關閉的用戶端，再檢查 /healthz 與 magpie-rust doctor，不要發出任何付費請求。",
    "startTitle": "一分鐘跑起來"
  },
  "ja": {
    "cBreaker": "スマホ遮断", "cBreakerHint": "押してみてください。新しいリクエストはローカルで HTTP 503、処理中のターンは完了します。",
    "headline": "暴走した Claude Code / Codex / OpenCode のループに API 請求を焼き尽くさせるのは終わりです。Magpie から無駄を削ぎ落とし、純 Rust のシングルバイナリに鍛え直しました。マイクロ秒のローカル遮断、OpenAI ↔ Anthropic の双方向ブリッジ、コマンド一発の接続と完全復元、そしてスマホのボタンひとつで即遮断。",
    "copyInstall": "コピー", "copied": "コピー済み", "copyPrompt": "プロンプトをコピー",
    "chip": "OpenAI ↔ Anthropic 双方向ブリッジに対応",
    "navWhy": "特長", "navDownload": "ダウンロード", "tryConsole": "ライブコンソールを試す",
    "consoleTitle": "ゲートウェイのすべてを、ひとつのコンソールで",
    "consoleLead": "クライアントの接続、プロトコル変換の切替、タスク上限の消費、ループの発生、スマホからの遮断を試せます。すべてこのページ内のシミュレーションで、あなたの PC には接続しません。",
    "cClients": "ワンクリック接続", "cBak": "接続のたびに .magpie-rust.bak を作成し、解除すると元のバイト列に戻します。",
    "cBridge": "プロトコル変換", "cPass": "そのまま転送", "cBudget": "タスク上限 · refactor-42",
    "cSend": "リクエスト送信", "cLoop": "ループを再現 ×4", "cPause": "スマホで遮断", "cResume": "再開", "cReset": "リセット",
    "cRunning": "● 稼働中", "cPaused": "❚❚ 一時停止",
    "cLogOk": "上流へ転送", "cLogBridged": "{from} → {to} に変換", "cLogBudget": "task_requests_exceeded · ローカルで拒否",
    "cLogDup": "duplicate_request · ループをローカルで遮断", "cLogPaused": "一時停止中 · ローカルで拒否、上流は呼びません",
    "cLogPauseOn": "スマホ遮断が有効 · 処理中のターンは完了まで継続", "cLogResume": "再開 · 転送を再開",
    "cLogWire": "{client} を接続 · .magpie-rust.bak を作成", "cLogUnwire": "{client} を解除 · 元のバイト列に復元",
    "cLogNoClient": "接続中のクライアントがありません · 先にオンにしてください", "cLogReset": "シミュレーションをリセット",
    "whyTitle": "開発者が乗り換える理由",
    "col1Tag": "課題", "col1Title": "直接接続と重いプロキシ",
    "col1a": "ループしたエージェントが気付くまで課金を続ける", "col1b": "クライアントごとにネイティブ API に縛られる",
    "col1c": "重いプロキシはカタログ・プラグイン・追加サービスの運用が必要", "col1d": "手作業の設定変更は失われやすい",
    "col2Tag": "ワンクリック防御", "col2Title": "ガードレールと双方向ブリッジ",
    "col2a": "タスク別のリクエスト数・バイト上限（HTTP 400 で変更すべきフラグを提示）", "col2b": "重複判定ウィンドウでループを上流に届く前に遮断",
    "col2c": "OpenAI ↔ Anthropic 双方向変換、フェイルクローズ、キー分離", "col2d": "トレイとスマホから HTTP 503 で新規リクエストを停止",
    "col3Tag": "ピュア Rust", "col3Title": "シングルバイナリ、失うものなし",
    "col3a": "6.7 MiB のバイナリ、待機時 RAM 4.6 MiB、JSON p50 +61 µs", "col3b": "上流のモデル ID をそのまま転送、カタログのずれなし",
    "col3c": "connect / disconnect と .magpie-rust.bak でバイト単位に復元", "col3d": "テレメトリなし。127.0.0.1 で動作。",
    "dlTitle": "すべてのプラットフォームに対応", "dlAndroid": "スマホ遮断 · 署名済み .apk",
    "agentTitle": "エージェントにインストールさせる", "agentLead": "この一文を Claude Code・Codex・OpenCode に貼り付けてください。",
    "agentPrompt": "github.com/wnzai/magpie-rust から Magpie-Rust をインストールし、リリースのチェックサムを検証して、上流とクライアントを私に確認し、magpie-rust init と magpie-rust up を実行、終了済みのクライアントを接続してから、課金リクエストを送らずに /healthz と magpie-rust doctor を確認してください。",
    "startTitle": "1 分で動かす"
  },
  "ko": {
    "cBreaker": "휴대폰 차단기", "cBreakerHint": "눌러 보세요. 새 요청은 로컬에서 HTTP 503, 진행 중인 턴은 끝까지 처리됩니다.",
    "headline": "폭주하는 Claude Code / Codex / OpenCode 루프가 API 요금을 태우게 두지 마세요. Magpie의 군더더기를 전부 덜어내고 순수 Rust 단일 바이너리로 벼려 냈습니다. 마이크로초 단위 로컬 차단, OpenAI ↔ Anthropic 양방향 브리지, 명령 한 줄로 연결과 무손실 복원, 휴대폰 버튼 하나로 즉시 차단.",
    "copyInstall": "복사", "copied": "복사됨", "copyPrompt": "프롬프트 복사",
    "chip": "OpenAI ↔ Anthropic 양방향 브리지 지원",
    "navWhy": "장점", "navDownload": "다운로드", "tryConsole": "라이브 콘솔 체험",
    "consoleTitle": "게이트웨이의 모든 것을 하나의 콘솔에서",
    "consoleLead": "클라이언트 연결, 프로토콜 브리지 전환, 작업 예산 소진, 루프 발생, 휴대폰 차단기를 직접 눌러 보세요. 모든 동작은 이 페이지 안에서만 시뮬레이션되며 컴퓨터에 연결하지 않습니다.",
    "cClients": "원클릭 연결", "cBak": "연결할 때마다 .magpie-rust.bak 백업을 만들고, 해제하면 원본 바이트로 복원합니다.",
    "cBridge": "프로토콜 브리지", "cPass": "그대로 전달", "cBudget": "작업 예산 · refactor-42",
    "cSend": "요청 보내기", "cLoop": "루프 재현 ×4", "cPause": "휴대폰 차단: 일시 중지", "cResume": "재개", "cReset": "초기화",
    "cRunning": "● 실행 중", "cPaused": "❚❚ 일시 중지",
    "cLogOk": "업스트림으로 전달", "cLogBridged": "{from} → {to} 변환", "cLogBudget": "task_requests_exceeded · 로컬에서 차단",
    "cLogDup": "duplicate_request · 루프를 로컬에서 차단", "cLogPaused": "일시 중지 · 로컬에서 차단, 업스트림 호출 없음",
    "cLogPauseOn": "휴대폰 차단기 작동 · 진행 중인 턴은 끝까지 처리", "cLogResume": "재개 · 다시 전달",
    "cLogWire": "{client} 연결 · .magpie-rust.bak 작성", "cLogUnwire": "{client} 해제 · 원본 바이트 복원",
    "cLogNoClient": "연결된 클라이언트가 없습니다 · 먼저 하나를 켜세요", "cLogReset": "시뮬레이션 초기화",
    "whyTitle": "개발자들이 갈아타는 이유",
    "col1Tag": "문제", "col1Title": "직접 호출과 무거운 프록시",
    "col1a": "루프에 빠진 에이전트가 누군가 알아챌 때까지 과금", "col1b": "클라이언트마다 고유 API에 묶임",
    "col1c": "무거운 프록시는 카탈로그, 플러그인, 추가 서비스를 운영해야 함", "col1d": "직접 수정한 클라이언트 설정은 잃어버리기 쉬움",
    "col2Tag": "원클릭 보호", "col2Title": "가드레일과 양방향 브리지",
    "col2a": "작업별 요청 수·바이트 예산 (HTTP 400이 바꿀 플래그를 알려 줌)", "col2b": "중복 감지 기간으로 업스트림 도달 전에 루프 차단",
    "col2c": "OpenAI ↔ Anthropic 양방향 브리지, 실패 시 차단, 키 분리", "col2d": "트레이와 휴대폰 차단기로 새 요청을 HTTP 503 일시 중지",
    "col3Tag": "순수 Rust", "col3Title": "단일 바이너리, 손실 없음",
    "col3a": "6.7 MiB 바이너리, 유휴 RAM 4.6 MiB, JSON p50 +61 µs", "col3b": "업스트림 모델 ID를 그대로 전달, 카탈로그 불일치 없음",
    "col3c": "connect / disconnect와 .magpie-rust.bak 바이트 단위 복원", "col3d": "텔레메트리 없음. 127.0.0.1에서 실행.",
    "dlTitle": "모든 플랫폼용 다운로드", "dlAndroid": "휴대폰 차단기 · 서명된 .apk",
    "agentTitle": "에이전트에게 설치 맡기기", "agentLead": "이 문장을 Claude Code, Codex 또는 OpenCode에 붙여 넣으세요.",
    "agentPrompt": "github.com/wnzai/magpie-rust에서 Magpie-Rust를 설치하고 릴리스 체크섬을 검증한 뒤, 업스트림과 클라이언트를 나에게 물어보고 magpie-rust init과 magpie-rust up을 실행해 종료된 클라이언트를 연결한 다음, 유료 요청 없이 /healthz와 magpie-rust doctor를 확인해 줘.",
    "startTitle": "1분 만에 시작"
  },
  "es": {
    "cBreaker": "CORTE MÓVIL", "cBreakerHint": "Púlsalo. Las nuevas solicitudes reciben HTTP 503 en local; los turnos en curso terminan.",
    "headline": "Deja de permitir que un bucle de Claude Code, Codex u OpenCode queme tu factura de API. Tomamos Magpie, le quitamos todo lo sobrante y lo forjamos en Rust puro: bloqueo local en microsegundos, puente OpenAI ↔ Anthropic en ambos sentidos, conexión y restauración con un comando, y un botón en el móvil que lo corta en el acto.",
    "copyInstall": "Copiar", "copied": "Copiado", "copyPrompt": "Copiar prompt",
    "chip": "Ya llegan los puentes bidireccionales OpenAI ↔ Anthropic",
    "navWhy": "Ventajas", "navDownload": "Descargar", "tryConsole": "Probar la consola",
    "consoleTitle": "Toda la pasarela en una sola consola",
    "consoleLead": "Conecta un cliente, cambia el puente de protocolo, agota un presupuesto, provoca un bucle o pulsa el corte desde el móvil. Todo ocurre dentro de esta página y nunca toca tu equipo.",
    "cClients": "CONEXIÓN EN UN CLIC", "cBak": "Cada conexión guarda una copia .magpie-rust.bak. Al desconectar se restauran los bytes originales.",
    "cBridge": "PUENTE DE PROTOCOLO", "cPass": "Paso directo", "cBudget": "PRESUPUESTO · refactor-42",
    "cSend": "Enviar solicitud", "cLoop": "Simular bucle ×4", "cPause": "Corte móvil: pausar", "cResume": "Reanudar", "cReset": "Reiniciar",
    "cRunning": "● En marcha", "cPaused": "❚❚ En pausa",
    "cLogOk": "reenviada al upstream", "cLogBridged": "traducida {from} → {to}", "cLogBudget": "task_requests_exceeded · bloqueada en local",
    "cLogDup": "duplicate_request · bucle bloqueado en local", "cLogPaused": "en pausa · bloqueada en local, sin llamar al upstream",
    "cLogPauseOn": "corte móvil activado · los turnos en curso terminan", "cLogResume": "reanudado · reenviando de nuevo",
    "cLogWire": "{client} conectado · .magpie-rust.bak guardado", "cLogUnwire": "{client} desconectado · bytes originales restaurados",
    "cLogNoClient": "ningún cliente conectado · activa uno primero", "cLogReset": "simulación reiniciada",
    "whyTitle": "Por qué se cambian los desarrolladores",
    "col1Tag": "EL PROBLEMA", "col1Title": "Llamadas directas y proxies pesados",
    "col1a": "Un agente en bucle factura hasta que alguien lo nota", "col1b": "Cada cliente queda atado a su API nativa",
    "col1c": "Los proxies pesados traen catálogos, plugins y servicios que mantener", "col1d": "Las configuraciones editadas a mano se pierden con facilidad",
    "col2Tag": "PROTECCIÓN EN UN CLIC", "col2Title": "Barreras y puentes bidireccionales",
    "col2a": "Presupuestos de solicitudes y bytes por tarea (HTTP 400 indica la opción a cambiar)", "col2b": "Bloqueo de bucles por ventana de duplicados antes de llegar al upstream",
    "col2c": "Puentes OpenAI ↔ Anthropic, cierre seguro y claves aisladas", "col2d": "Bandeja y corte móvil pausan nuevas solicitudes con HTTP 503",
    "col3Tag": "RUST PURO", "col3Title": "Un binario, nada se pierde",
    "col3a": "Binario de 6.7 MiB, 4.6 MiB de RAM en reposo, JSON p50 +61 µs", "col3b": "Reenvía los ID de modelo sin cambios, sin catálogo desfasado",
    "col3c": "connect / disconnect con restauración exacta desde .magpie-rust.bak", "col3d": "Sin telemetría. Funciona en 127.0.0.1.",
    "dlTitle": "Descarga para cada plataforma", "dlAndroid": "Corte móvil · .apk firmado",
    "agentTitle": "Deja que tu agente lo instale", "agentLead": "Pega esta frase en Claude Code, Codex u OpenCode.",
    "agentPrompt": "Instala Magpie-Rust desde github.com/wnzai/magpie-rust, verifica el checksum de la versión, pregúntame mi upstream y mi cliente, ejecuta magpie-rust init y magpie-rust up, conecta el cliente cerrado y luego comprueba /healthz y magpie-rust doctor sin hacer ninguna solicitud de pago.",
    "startTitle": "En marcha en un minuto"
  },
  "de": {
    "cBreaker": "HANDY-NOT-AUS", "cBreakerHint": "Drück ihn. Neue Anfragen bekommen lokal HTTP 503, laufende Turns laufen zu Ende.",
    "headline": "Schluss damit, dass eine Claude-Code-, Codex- oder OpenCode-Schleife deine API-Rechnung verbrennt. Magpie, bis aufs Wesentliche entkernt und in reinem Rust geschmiedet: lokale Blockade in Mikrosekunden, OpenAI ↔ Anthropic in beide Richtungen, Anbinden und Zurücksetzen mit einem Befehl und ein Handy-Knopf, der sofort abschaltet.",
    "copyInstall": "Kopieren", "copied": "Kopiert", "copyPrompt": "Prompt kopieren",
    "chip": "Bidirektionale OpenAI ↔ Anthropic-Brücken sind da",
    "navWhy": "Vorteile", "navDownload": "Download", "tryConsole": "Live-Konsole testen",
    "consoleTitle": "Das ganze Gateway in einer Konsole",
    "consoleLead": "Client anbinden, Protokollbrücke umschalten, Aufgabenbudget aufbrauchen, Schleife auslösen oder den Not-Aus am Handy drücken. Alles läuft nur auf dieser Seite und berührt deinen Rechner nicht.",
    "cClients": "ANBINDUNG PER KLICK", "cBak": "Jede Anbindung legt eine .magpie-rust.bak an. Trennen stellt die Originalbytes wieder her.",
    "cBridge": "PROTOKOLLBRÜCKE", "cPass": "Durchreichen", "cBudget": "AUFGABENBUDGET · refactor-42",
    "cSend": "Anfrage senden", "cLoop": "Schleife simulieren ×4", "cPause": "Handy-Not-Aus: pausieren", "cResume": "Fortsetzen", "cReset": "Zurücksetzen",
    "cRunning": "● Läuft", "cPaused": "❚❚ Pausiert",
    "cLogOk": "an Upstream weitergeleitet", "cLogBridged": "übersetzt {from} → {to}", "cLogBudget": "task_requests_exceeded · lokal blockiert",
    "cLogDup": "duplicate_request · Schleife lokal blockiert", "cLogPaused": "pausiert · lokal blockiert, Upstream nicht aufgerufen",
    "cLogPauseOn": "Handy-Not-Aus aktiv · laufende Turns werden beendet", "cLogResume": "fortgesetzt · leitet wieder weiter",
    "cLogWire": "{client} angebunden · .magpie-rust.bak geschrieben", "cLogUnwire": "{client} getrennt · Originalbytes wiederhergestellt",
    "cLogNoClient": "kein Client angebunden · zuerst einen einschalten", "cLogReset": "Simulation zurückgesetzt",
    "whyTitle": "Warum Entwickler wechseln",
    "col1Tag": "DAS PROBLEM", "col1Title": "Direkte Aufrufe und schwere Proxys",
    "col1a": "Ein Agent in der Schleife kostet Geld, bis es jemand merkt", "col1b": "Jeder Client hängt an seiner nativen API",
    "col1c": "Schwere Proxys bringen Kataloge, Plugins und Dienste mit", "col1d": "Von Hand geänderte Client-Konfigurationen gehen leicht verloren",
    "col2Tag": "SCHUTZ PER KLICK", "col2Title": "Leitplanken und Brücken in beide Richtungen",
    "col2a": "Anfrage- und Byte-Budgets pro Aufgabe (HTTP 400 nennt die zu ändernde Option)", "col2b": "Schleifenschutz per Duplikatfenster, bevor der Upstream etwas sieht",
    "col2c": "OpenAI ↔ Anthropic-Brücken, sicher geschlossen, getrennte Schlüssel", "col2d": "Tray und Handy-Not-Aus pausieren neue Anfragen mit HTTP 503",
    "col3Tag": "REINES RUST", "col3Title": "Eine Binärdatei, nichts geht verloren",
    "col3a": "6.7 MiB Binärdatei, 4.6 MiB RAM im Leerlauf, JSON p50 +61 µs", "col3b": "Reicht Upstream-Modell-IDs unverändert durch, kein Katalogdrift",
    "col3c": "connect / disconnect mit bytegenauer Wiederherstellung aus .magpie-rust.bak", "col3d": "Keine Telemetrie. Läuft auf 127.0.0.1.",
    "dlTitle": "Download für jede Plattform", "dlAndroid": "Handy-Not-Aus · signierte .apk",
    "agentTitle": "Lass deinen Agenten installieren", "agentLead": "Füge diesen Satz in Claude Code, Codex oder OpenCode ein.",
    "agentPrompt": "Installiere Magpie-Rust von github.com/wnzai/magpie-rust, prüfe die Release-Prüfsumme, frag mich nach Upstream und Client, führe magpie-rust init und magpie-rust up aus, binde den geschlossenen Client an und prüfe dann /healthz und magpie-rust doctor, ohne eine kostenpflichtige Anfrage zu senden.",
    "startTitle": "In einer Minute startklar"
  },
  "fr": {
    "cBreaker": "COUPE-CIRCUIT MOBILE", "cBreakerHint": "Appuyez. Les nouvelles requêtes reçoivent HTTP 503 en local ; les tours en cours se terminent.",
    "headline": "Ne laissez plus une boucle de Claude Code, Codex ou OpenCode brûler votre facture d’API. Magpie, dégraissé jusqu’à l’os et forgé en Rust pur : blocage local en microsecondes, pont OpenAI ↔ Anthropic dans les deux sens, câblage et restauration en une commande, et un bouton sur le téléphone qui coupe tout sur-le-champ.",
    "copyInstall": "Copier", "copied": "Copié", "copyPrompt": "Copier le prompt",
    "chip": "Les ponts bidirectionnels OpenAI ↔ Anthropic sont arrivés",
    "navWhy": "Avantages", "navDownload": "Télécharger", "tryConsole": "Essayer la console",
    "consoleTitle": "Toute la passerelle dans une seule console",
    "consoleLead": "Connectez un client, basculez le pont de protocole, épuisez un quota, déclenchez une boucle ou actionnez le coupe-circuit mobile. Tout se passe dans cette page, sans jamais toucher votre ordinateur.",
    "cClients": "CONNEXION EN UN CLIC", "cBak": "Chaque connexion crée une sauvegarde .magpie-rust.bak. La déconnexion restaure les octets d’origine.",
    "cBridge": "PONT DE PROTOCOLE", "cPass": "Transmission directe", "cBudget": "QUOTA DE TÂCHE · refactor-42",
    "cSend": "Envoyer une requête", "cLoop": "Simuler une boucle ×4", "cPause": "Coupe-circuit : pause", "cResume": "Reprendre", "cReset": "Réinitialiser",
    "cRunning": "● En marche", "cPaused": "❚❚ En pause",
    "cLogOk": "transmise à l’upstream", "cLogBridged": "traduite {from} → {to}", "cLogBudget": "task_requests_exceeded · bloquée localement",
    "cLogDup": "duplicate_request · boucle bloquée localement", "cLogPaused": "en pause · bloquée localement, upstream non appelé",
    "cLogPauseOn": "coupe-circuit mobile activé · les tours en cours se terminent", "cLogResume": "reprise · transmission rétablie",
    "cLogWire": "{client} connecté · .magpie-rust.bak écrit", "cLogUnwire": "{client} déconnecté · octets d’origine restaurés",
    "cLogNoClient": "aucun client connecté · activez-en un d’abord", "cLogReset": "simulation réinitialisée",
    "whyTitle": "Pourquoi les développeurs changent",
    "col1Tag": "LE PROBLÈME", "col1Title": "Appels directs et proxys lourds",
    "col1a": "Un agent en boucle facture jusqu’à ce que quelqu’un s’en aperçoive", "col1b": "Chaque client reste lié à son API native",
    "col1c": "Les proxys lourds imposent catalogues, plugins et services à maintenir", "col1d": "Les configurations modifiées à la main se perdent facilement",
    "col2Tag": "PROTECTION EN UN CLIC", "col2Title": "Garde-fous et ponts bidirectionnels",
    "col2a": "Quotas de requêtes et d’octets par tâche (HTTP 400 indique l’option à changer)", "col2b": "Blocage des boucles par fenêtre de doublons avant l’upstream",
    "col2c": "Ponts OpenAI ↔ Anthropic, fermeture sûre, clés isolées", "col2d": "Zone de notification et coupe-circuit mobile suspendent les requêtes en HTTP 503",
    "col3Tag": "RUST PUR", "col3Title": "Un binaire, rien de perdu",
    "col3a": "Binaire de 6.7 MiB, 4.6 MiB de RAM au repos, JSON p50 +61 µs", "col3b": "Transmet les ID de modèle tels quels, sans dérive de catalogue",
    "col3c": "connect / disconnect avec restauration exacte depuis .magpie-rust.bak", "col3d": "Aucune télémétrie. Fonctionne sur 127.0.0.1.",
    "dlTitle": "Téléchargement pour chaque plateforme", "dlAndroid": "Coupe-circuit mobile · .apk signé",
    "agentTitle": "Laissez votre agent l’installer", "agentLead": "Collez cette phrase dans Claude Code, Codex ou OpenCode.",
    "agentPrompt": "Installe Magpie-Rust depuis github.com/wnzai/magpie-rust, vérifie la somme de contrôle de la version, demande-moi mon upstream et mon client, lance magpie-rust init et magpie-rust up, connecte le client fermé puis vérifie /healthz et magpie-rust doctor sans faire de requête payante.",
    "startTitle": "Opérationnel en une minute"
  }
};
for (const [lang, extra] of Object.entries(heroStrings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
const stageStrings = {
  "en": {
    "heroOverline": "Pure Rust · 1:1 Magpie core · MIT",
    "heroTitle": "All your plans, one pool.",
    "heroTagline": "Pure Rust: the Magpie core, 1:1, plus anti-loop budgets and a phone kill-switch.",
    "headline": "Pool every API account, point Claude Code, Codex, OpenCode or Gemini CLI at any provider/model or failover group, with automatic failover on 429 / quota / connect failures and zero silent double-billing on 5xx (requires Idempotency-Key or --failover-on-5xx). One 6.7 MiB binary with per-task budgets, local loop blocking, and a phone kill-switch.",
    "cAgents": "Agents → provider/model",
    "cAgentsHint": "click to switch",
    "cQuota": "Quota · tokens",
    "cLogRouted": "routed to {route}",
    "cLogLimited": "rate limited · trying next account",
    "cLogFailover": "failover → {to}",
    "cLogBind": "bound to {route}",
    "cLogProfile": "profile {profile} active · all agents rebound",
    "agentPrompt": "Install magpie-rust from github.com/wnzai/magpie-rust, verify the release checksum, add my providers with magpie-rust provider add, create a failover group, bind my agent with magpie-rust claude group/<name>, run magpie-rust up and magpie-rust doctor, then show magpie-rust quota without making a paid request.",
    "themeToggle": "Toggle dark mode"
  },
  "zh-CN": {
    "heroOverline": "纯 Rust · 1:1 复刻 Magpie 核心 · MIT",
    "heroTitle": "所有套餐，一个池子。",
    "heroTagline": "纯 Rust：1:1 复刻 Magpie 核心体验，外加防循环预算与手机一键熔断。",
    "headline": "把所有 API 账号汇成一个池，让 Claude Code、Codex、OpenCode、Gemini CLI 一键指向任意 provider/model 或故障转移组，429 / 额度耗尽 / 连不上自动换号，5xx 默认防重复计费（需 Idempotency-Key 或 --failover-on-5xx）。一个 6.7 MiB 单二进制，自带按任务防死循环预算和手机一键急停。",
    "cAgents": "Agents → provider/model",
    "cAgentsHint": "点击切换",
    "cQuota": "配额 · Token",
    "cLogRouted": "已路由到 {route}",
    "cLogLimited": "触发限流 · 尝试下一个账号",
    "cLogFailover": "故障转移 → {to}",
    "cLogBind": "已绑定到 {route}",
    "cLogProfile": "已切换到 {profile} · 所有 Agent 已重新绑定",
    "agentPrompt": "从 github.com/wnzai/magpie-rust 安装 magpie-rust，校验发布包的 checksum，用 magpie-rust provider add 添加我的 Provider，创建一个故障转移组，用 magpie-rust claude group/<name> 绑定我的 Agent，运行 magpie-rust up 和 magpie-rust doctor，最后在不产生付费请求的前提下展示 magpie-rust quota。",
    "themeToggle": "切换深色模式"
  },
  "zh-TW": {
    "heroOverline": "純 Rust · 1:1 復刻 Magpie 核心 · MIT",
    "heroTitle": "所有方案，一個池子。",
    "heroTagline": "純 Rust：1:1 復刻 Magpie 核心體驗，外加防迴圈預算與手機一鍵熔斷。",
    "headline": "把所有 API 帳號匯成一個池，讓 Claude Code、Codex、OpenCode、Gemini CLI 一鍵指向任意 provider/model 或故障轉移組，429 / 額度耗盡 / 連不上自動換號，5xx 預設防重複計費（需 Idempotency-Key 或 --failover-on-5xx）。一個 6.7 MiB 單一執行檔，內建按任務預算與手機一鍵急停。",
    "cAgents": "Agents → provider/model",
    "cAgentsHint": "點擊切換",
    "cQuota": "配額 · Token",
    "cLogRouted": "已路由到 {route}",
    "cLogLimited": "觸發限流 · 嘗試下一個帳號",
    "cLogFailover": "故障轉移 → {to}",
    "cLogBind": "已綁定到 {route}",
    "cLogProfile": "已切換到 {profile} · 所有 Agent 已重新綁定",
    "agentPrompt": "從 github.com/wnzai/magpie-rust 安裝 magpie-rust，驗證發行檔的 checksum，用 magpie-rust provider add 新增我的 Provider，建立一個故障轉移組，用 magpie-rust claude group/<name> 綁定我的 Agent，執行 magpie-rust up 和 magpie-rust doctor，最後在不產生付費請求的前提下顯示 magpie-rust quota。",
    "themeToggle": "切換深色模式"
  },
  "ja": {
    "heroOverline": "Pure Rust · Magpie コアを 1:1 再現 · MIT",
    "heroTitle": "すべてのプランを、ひとつのプールに。",
    "heroTagline": "Pure Rust：Magpie のコア体験を 1:1 で再現し、ループ防止予算とスマホ遮断ボタンを追加。",
    "headline": "すべての API アカウントをプールにまとめ、Claude Code・Codex・OpenCode・Gemini CLI を任意の provider/model やフェイルオーバーグループに向けられます。429・クォータ切れ・接続失敗は自動切替、5xx は二重課金防止のためデフォルト非リプレイ（Idempotency-Key または --failover-on-5xx 指定時のみ）。6.7 MiB の単一バイナリにタスク予算・ループ遮断・スマホ緊急停止を搭載。",
    "cAgents": "エージェント → provider/model",
    "cAgentsHint": "クリックで切替",
    "cQuota": "クォータ · トークン",
    "cLogRouted": "{route} へルーティング",
    "cLogLimited": "レート制限 · 次のアカウントを試行",
    "cLogFailover": "フェイルオーバー → {to}",
    "cLogBind": "{route} に割り当て",
    "cLogProfile": "プロファイル {profile} を有効化 · 全エージェントを再割り当て",
    "agentPrompt": "github.com/wnzai/magpie-rust から magpie-rust をインストールし、リリースのチェックサムを検証してください。magpie-rust provider add でプロバイダーを追加し、フェイルオーバーグループを作成、magpie-rust claude group/<name> でエージェントを割り当て、magpie-rust up と magpie-rust doctor を実行し、有料リクエストを送らずに magpie-rust quota を表示してください。",
    "themeToggle": "ダークモード切替"
  },
  "ko": {
    "heroOverline": "Pure Rust · Magpie 코어 1:1 재현 · MIT",
    "heroTitle": "모든 요금제를, 하나의 풀로.",
    "heroTagline": "Pure Rust: Magpie 핵심 경험을 1:1로 재현하고, 루프 방지 예산과 휴대폰 차단 버튼을 더했습니다.",
    "headline": "모든 API 계정을 하나의 풀로 묶고 Claude Code·Codex·OpenCode·Gemini CLI를 원하는 provider/model 또는 페일오버 그룹에 연결하세요. 429·할당량 초과·연결 실패는 자동 전환하고 5xx는 중복 과금 방지를 위해 기본 재전송하지 않습니다(Idempotency-Key 또는 --failover-on-5xx 필요). 6.7 MiB 단일 바이너리에 작업별 예산, 루프 차단, 휴대폰 긴급 정지를 담았습니다.",
    "cAgents": "에이전트 → provider/model",
    "cAgentsHint": "클릭해 전환",
    "cQuota": "할당량 · 토큰",
    "cLogRouted": "{route}(으)로 라우팅",
    "cLogLimited": "속도 제한 · 다음 계정 시도",
    "cLogFailover": "페일오버 → {to}",
    "cLogBind": "{route}에 연결",
    "cLogProfile": "프로필 {profile} 활성 · 모든 에이전트 재연결",
    "agentPrompt": "github.com/wnzai/magpie-rust에서 magpie-rust를 설치하고 릴리스 체크섬을 검증해 줘. magpie-rust provider add로 프로바이더를 추가하고 페일오버 그룹을 만든 뒤 magpie-rust claude group/<name>으로 에이전트를 연결해. magpie-rust up과 magpie-rust doctor를 실행하고, 유료 요청 없이 magpie-rust quota를 보여 줘.",
    "themeToggle": "다크 모드 전환"
  },
  "es": {
    "heroOverline": "Rust puro · núcleo de Magpie 1:1 · MIT",
    "heroTitle": "Todos tus planes, un solo pool.",
    "heroTagline": "Rust puro: el núcleo de Magpie 1:1, con presupuestos anti-bucle y un interruptor en el móvil.",
    "headline": "Junta todas tus cuentas de API, apunta Claude Code, Codex, OpenCode o Gemini CLI a cualquier provider/model o grupo de failover: cambia solo ante 429, cuota agotada o error de conexión y protege contra doble cobro en 5xx (requiere Idempotency-Key o --failover-on-5xx). Un binario de 6.7 MiB con presupuestos por tarea, freno anti-bucles y parada móvil.",
    "cAgents": "Agentes → provider/model",
    "cAgentsHint": "clic para cambiar",
    "cQuota": "Cuota · tokens",
    "cLogRouted": "enrutado a {route}",
    "cLogLimited": "límite de tasa · probando la siguiente cuenta",
    "cLogFailover": "failover → {to}",
    "cLogBind": "asignado a {route}",
    "cLogProfile": "perfil {profile} activo · agentes reasignados",
    "agentPrompt": "Instala magpie-rust desde github.com/wnzai/magpie-rust, verifica el checksum de la versión, añade mis proveedores con magpie-rust provider add, crea un grupo de failover, asigna mi agente con magpie-rust claude group/<name>, ejecuta magpie-rust up y magpie-rust doctor y muestra magpie-rust quota sin hacer ninguna petición de pago.",
    "themeToggle": "Cambiar modo oscuro"
  },
  "de": {
    "heroOverline": "Reines Rust · Magpie-Kern 1:1 · MIT",
    "heroTitle": "Alle Tarife, ein Pool.",
    "heroTagline": "Reines Rust: der Magpie-Kern 1:1, dazu Anti-Loop-Budgets und ein Not-Aus am Handy.",
    "headline": "Bündle alle API-Konten, richte Claude Code, Codex, OpenCode oder Gemini CLI auf ein beliebiges provider/model oder eine Failover-Gruppe: automatischer Wechsel bei 429, Kontingent-Ende oder Verbindungsfehler, kein stilles Doppel-Billing bei 5xx (Idempotency-Key oder --failover-on-5xx erforderlich). Ein 6.7-MiB-Binary mit Task-Budgets, Loop-Sperre und Handy-Not-Aus.",
    "cAgents": "Agenten → provider/model",
    "cAgentsHint": "klicken zum Wechseln",
    "cQuota": "Kontingent · Tokens",
    "cLogRouted": "geroutet an {route}",
    "cLogLimited": "Rate-Limit · nächstes Konto wird versucht",
    "cLogFailover": "Failover → {to}",
    "cLogBind": "zugewiesen an {route}",
    "cLogProfile": "Profil {profile} aktiv · alle Agenten neu zugewiesen",
    "agentPrompt": "Installiere magpie-rust von github.com/wnzai/magpie-rust, prüfe die Release-Prüfsumme, füge meine Provider mit magpie-rust provider add hinzu, lege eine Failover-Gruppe an, weise meinen Agenten mit magpie-rust claude group/<name> zu, starte magpie-rust up und magpie-rust doctor und zeige magpie-rust quota, ohne eine kostenpflichtige Anfrage zu senden.",
    "themeToggle": "Dunkelmodus umschalten"
  },
  "fr": {
    "heroOverline": "Rust pur · cœur de Magpie 1:1 · MIT",
    "heroTitle": "Tous vos forfaits, un seul pool.",
    "heroTagline": "Rust pur : le cœur de Magpie en 1:1, plus des budgets anti-boucle et un coupe-circuit mobile.",
    "headline": "Regroupez tous vos comptes API, pointez Claude Code, Codex, OpenCode ou Gemini CLI vers n’importe quel provider/model ou groupe de basculement : bascule auto sur 429, quota épuisé ou erreur de connexion, sans double facturation silencieuse sur 5xx (Idempotency-Key ou --failover-on-5xx requis). Un binaire de 6.7 MiB avec budgets par tâche, blocage anti-boucle et arrêt mobile.",
    "cAgents": "Agents → provider/model",
    "cAgentsHint": "cliquer pour changer",
    "cQuota": "Quota · tokens",
    "cLogRouted": "routé vers {route}",
    "cLogLimited": "limite de débit · compte suivant",
    "cLogFailover": "basculement → {to}",
    "cLogBind": "attribué à {route}",
    "cLogProfile": "profil {profile} actif · agents réattribués",
    "agentPrompt": "Installe magpie-rust depuis github.com/wnzai/magpie-rust, vérifie la somme de contrôle de la version, ajoute mes fournisseurs avec magpie-rust provider add, crée un groupe de basculement, attribue mon agent avec magpie-rust claude group/<name>, lance magpie-rust up et magpie-rust doctor, puis affiche magpie-rust quota sans requête payante.",
    "themeToggle": "Basculer le mode sombre"
  }
};
for (const [lang, extra] of Object.entries(stageStrings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
const v2Strings = {
  "en": {
    "navDemo": "Live Demo", "navCompare": "Compare", "starCta": "Star", "starHero": "Star on GitHub", "allPlatforms": "All platforms ↓",
    "heroOverlineV2": "51K-star Magpie rewrite · 17× smaller · MIT",
    "micro1": "Claude Code & Codex 0.179.0 verified", "micro2": "Zero silent 5xx double-billing", "micro3": ".magpie-rust.bak byte-exact restore",
    "cSim429": "⚡ Simulate 429", "cPoolStat": "5xx replay",
    "bandKicker": "MAGPIE (51K★) vs MAGPIE-RUST — VERIFIED NUMBERS",
    "bandSource": "v0.12.2 release assets · v0.5.0 local mock baseline · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "CLI Binary (macOS arm64)", "mBinSub": "vs 111.1 MiB Magpie CLI · 6.1 MiB vs 44.5 MiB DMG",
    "mRamLabel": "Resident Memory (RSS)", "mRamVs": "Idle RSS · 5.6 MiB after 2,000-req load · zero GC",
    "mLatLabel": "Gateway Overhead (p50)", "mLatVs": "JSON p50 · +91 µs SSE · 14.8k req/s local mock",
    "mApkLabel": "Phone Kill-Switch APK", "mApkVs": "Offline release-signed · zero cloud · instant HTTP 503",
    "uniqueTag": "EXCLUSIVE IN PURE RUST",
    "u1": "5xx Anti-Double-Billing", "u2": "Per-Task Anti-Loop Budgets (HTTP 400)", "u3": "Phone One-Tap Kill-Switch (HTTP 503)", "u4": "Byte-Exact .magpie-rust.bak Restore", "u5": "Real Claude Code & Codex 0.179.0 Bridges",
    "whyLead": "Everything you love about 51K-star Magpie’s daily CLI workflow — rebuilt in pure Rust for zero bloat, provable safety against runaway loops, and instant mobile cutoff.",
    "cmpDim": "Dimension", "cmpDirect": "Direct / Unmanaged Keys",
    "cmpBin": "CLI binary (macOS arm64)", "cmpDmg": "Desktop installer (macOS)", "cmpRam": "Idle / loaded RAM", "cmpLat": "Added p50 latency",
    "cmpCli": "1:1 Magpie CLI workflow", "cmp429": "429 & cross-protocol failover", "cmp5xx": "5xx anti-double-billing",
    "cmpLoop": "Per-task anti-loop budgets", "cmpPhone": "Phone one-tap kill-switch", "cmpRestore": "Byte-exact config restore", "cmpPrivacy": "In-memory privacy redaction", "cmpCost": "Cost tracking", "cmpUsage": "Least-used (usage) routing",
    "b1Tag": "SAFE FAILOVER & BRIDGES", "b1Title": "Automatic on 429. Never silently double-bills on 5xx.",
    "b1Desc": "Failover groups switch automatically only on guaranteed-unprocessed failures (connect errors, HTTP 429, 402/422 quota). Ambiguous POST 5xx and timeouts never silently replay unless you supply Idempotency-Key with --shared-idempotency or explicitly pass --failover-on-5xx.",
    "b2Tag": "1:1 MAGPIE WORKFLOW", "b2Title": "Muscle memory intact.",
    "b2Desc": "Add accounts, group plans, bind any agent, save profiles, and inspect token usage — zero catalog drift.",
    "b3Tag": "LOSSLESS WIRING", "b3Title": "Byte-exact .magpie-rust.bak restore.",
    "b3Desc": "Before touching Claude Code, Codex, or OpenCode configs, Magpie-Rust writes a lossless backup and marker. Disconnect restores the exact original bytes — or warns if you edited the file yourself.",
    "b4Tag": "ANTI-LOOP GUARDRAILS + MOBILE BREAKER", "b4Title": "Stop runaway loops at 400. Cut everything from your phone at 503.",
    "b4Desc": "Identical retries inside the duplicate window and tasks exceeding X-Magpie-Task-Id request or byte caps stop locally with HTTP 400 before the upstream ever sees them. Away from your desk? Tap PAUSE over LAN HTTPS to reject new requests with HTTP 503 while in-flight turns finish.",
    "starBannerTitle": "Saved you a 429 stall or a runaway bill?",
    "starBannerBody": "Star Magpie-Rust on GitHub — MIT licensed, pure Rust, zero telemetry. Inspired by upstream yetone/magpie."
  },
  "zh-CN": {
    "navDemo": "在线演示", "navCompare": "硬核对比", "starCta": "Star", "starHero": "点个 Star", "allPlatforms": "全部平台 ↓",
    "heroOverlineV2": "5.1 万星 Magpie 纯 Rust 重写 · 体积小 17 倍 · MIT",
    "micro1": "实测兼容 Claude Code 与 Codex 0.179.0", "micro2": "5xx 默认防重复计费", "micro3": ".magpie-rust.bak 配置逐字节还原",
    "cSim429": "⚡ 模拟 429 换号", "cPoolStat": "5xx 自动重放",
    "bandKicker": "MAGPIE (5.1万★) vs MAGPIE-RUST — 真实可复现数据",
    "bandSource": "v0.12.2 发行包 · v0.5.0 本机 mock 实测 · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "CLI 单二进制 (macOS arm64)", "mBinSub": "对比 111.1 MiB Magpie CLI · 桌面 DMG 6.1 vs 44.5 MiB",
    "mRamLabel": "常驻内存 (RSS)", "mRamVs": "空闲 4.6 MiB · 压测后 5.6 MiB · 零 GC 停顿",
    "mLatLabel": "网关附加延迟 (p50)", "mLatVs": "JSON +61 µs · SSE +91 µs · 本机 14.8k req/s",
    "mApkLabel": "手机急停 APK", "mApkVs": "离线正式签名 · 零云端依赖 · 局域网即刻 503",
    "uniqueTag": "纯 RUST 独有护城河",
    "u1": "5xx 防重复计费", "u2": "按任务防死循环预算 (HTTP 400)", "u3": "手机一键急停 (HTTP 503)", "u4": ".magpie-rust.bak 逐字节还原", "u5": "真实 Claude Code & Codex 0.179.0 桥接",
    "whyLead": "1:1 承接 5.1 万星 Magpie 的日常命令行肌肉记忆——纯 Rust 重写砍掉臃肿，补齐防死循环烧账单与手机一键急停。",
    "cmpDim": "对比项", "cmpDirect": "直连上游 / 手管 Key",
    "cmpBin": "CLI 二进制体积 (macOS arm64)", "cmpDmg": "桌面安装包 (macOS)", "cmpRam": "空闲 / 压测后内存", "cmpLat": "附加 p50 延迟",
    "cmpCli": "1:1 承接 Magpie 命令", "cmp429": "429 自动换号与跨协议故障转移", "cmp5xx": "5xx 防重复计费保护",
    "cmpLoop": "按任务防死循环预算", "cmpPhone": "手机一键急停", "cmpRestore": "配置逐字节还原", "cmpPrivacy": "隐私脱敏（仅存内存）", "cmpCost": "费用统计", "cmpUsage": "usage 最少用量路由",
    "b1Tag": "安全故障转移与双向桥接", "b1Title": "429 秒切下一家，5xx 绝不悄悄重复扣费。",
    "b1Desc": "故障转移组默认仅在“确定未被处理”的错误时自动切换（连接失败、HTTP 429、402/422 额度耗尽）。模糊的 POST 5xx 与超时绝不默认重放，需显式开启 --shared-idempotency + Idempotency-Key 或 --failover-on-5xx；跨协议桥接严格隔离凭据。",
    "b2Tag": "1:1 MAGPIE 日常用法", "b2Title": "零学习成本，命令照旧。",
    "b2Desc": "添加账号、建故障转移组、绑定任意 Agent、保存场景、查看真实 Token 台账——原样转发模型 ID，零目录漂移。",
    "b3Tag": "无损接线与还原", "b3Title": ".magpie-rust.bak 逐字节无损还原。",
    "b3Desc": "修改 Claude Code / Codex / OpenCode 配置前先写无损备份与标记文件，断开时逐字节恢复原貌；若你手动改过文件则会先提醒而不覆盖。",
    "b4Tag": "防死循环护栏 + 手机熔断", "b4Title": "死循环拦在 400，人不在电脑旁手机一键 503 急停。",
    "b4Desc": "重复窗口内的相同重试或超出 X-Magpie-Task-Id 配额的请求直接在本地返回 HTTP 400，上游根本收不到。离开工位也能通过局域网 HTTPS 一键 PAUSE，新请求即刻 503、进行中对话平滑收尾。",
    "starBannerTitle": "帮你躲过一次 429 断档或死循环烧账单？",
    "starBannerBody": "欢迎到 GitHub 点个 Star 支持——MIT 开源、纯 Rust、零遥测，致敬上游 yetone/magpie。"
  },
  "zh-TW": {
    "navDemo": "線上展示", "navCompare": "硬核對比", "starCta": "Star", "starHero": "點個 Star", "allPlatforms": "全部平台 ↓",
    "heroOverlineV2": "5.1 萬星 Magpie 純 Rust 重寫 · 體積小 17 倍 · MIT",
    "micro1": "實測相容 Claude Code 與 Codex 0.179.0", "micro2": "5xx 預設防重複計費", "micro3": ".magpie-rust.bak 設定逐位元組還原",
    "cSim429": "⚡ 模擬 429 換號", "cPoolStat": "5xx 自動重放",
    "bandKicker": "MAGPIE (5.1萬★) vs MAGPIE-RUST — 真實可復現數據",
    "bandSource": "v0.12.2 發行檔 · v0.5.0 本機 mock 實測 · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "CLI 單一執行檔 (macOS arm64)", "mBinSub": "對比 111.1 MiB Magpie CLI · DMG 6.1 vs 44.5 MiB",
    "mRamLabel": "常駐記憶體 (RSS)", "mRamVs": "空閒 4.6 MiB · 壓測後 5.6 MiB · 零 GC",
    "mLatLabel": "閘道附加延遲 (p50)", "mLatVs": "JSON +61 µs · SSE +91 µs · 14.8k req/s",
    "mApkLabel": "手機急停 APK", "mApkVs": "離線正式簽名 · 零雲端 · 即刻 HTTP 503",
    "uniqueTag": "純 RUST 獨有護城河",
    "u1": "5xx 防重複計費", "u2": "按任務防迴圈預算 (HTTP 400)", "u3": "手機一鍵急停 (HTTP 503)", "u4": ".magpie-rust.bak 逐位元組還原", "u5": "真實 Claude Code & Codex 0.179.0 橋接",
    "whyLead": "1:1 承接 5.1 萬星 Magpie 的日常指令體驗——純 Rust 重寫砍掉臃腫，補齊防無限迴圈燒帳單與手機一鍵急停。",
    "cmpDim": "對比項", "cmpDirect": "直連上游 / 手管 Key",
    "cmpBin": "CLI 執行檔體積 (macOS arm64)", "cmpDmg": "桌面安裝檔 (macOS)", "cmpRam": "空閒 / 壓測後記憶體", "cmpLat": "附加 p50 延遲",
    "cmpCli": "1:1 承接 Magpie 指令", "cmp429": "429 自動換號與跨協定故障轉移", "cmp5xx": "5xx 防重複計費保護",
    "cmpLoop": "按任務防迴圈預算", "cmpPhone": "手機一鍵急停", "cmpRestore": "設定逐位元組還原", "cmpPrivacy": "隱私脫敏（僅存記憶體）", "cmpCost": "費用統計", "cmpUsage": "usage 最少用量路由",
    "b1Tag": "安全故障轉移與雙向橋接", "b1Title": "429 秒切下一家，5xx 絕不悄悄重複扣費。",
    "b1Desc": "故障轉移組預設僅在確定未被處理的錯誤時自動切換（連線失敗、HTTP 429、402/422 額度耗盡）。模糊的 POST 5xx 與逾時絕不預設重放。",
    "b2Tag": "1:1 MAGPIE 日常用法", "b2Title": "零學習成本，指令照舊。",
    "b2Desc": "新增帳號、建立故障轉移組、綁定任意 Agent、儲存場景、檢視真實 Token 台帳。",
    "b3Tag": "無損接線與還原", "b3Title": ".magpie-rust.bak 逐位元組還原。",
    "b3Desc": "修改用戶端設定前先寫無損備份，斷開時逐位元組還原原貌。",
    "b4Tag": "防迴圈護欄 + 手機熔斷", "b4Title": "迴圈攔在 400，人不在電腦旁手機一鍵 503 急停。",
    "b4Desc": "重複請求與超額任務本地返回 HTTP 400，遠端局域網 HTTPS 一鍵 PAUSE 回傳 HTTP 503。",
    "starBannerTitle": "幫你躲過一次 429 斷檔或迴圈燒帳單？",
    "starBannerBody": "歡迎到 GitHub 點個 Star 支持——MIT 開源、純 Rust、零遙測，致敬上游 yetone/magpie。"
  },
  "ja": {
    "navDemo": "ライブデモ", "navCompare": "比較", "starCta": "Star", "starHero": "GitHub で Star", "allPlatforms": "全プラットフォーム ↓",
    "heroOverlineV2": "5.1万★ Magpie の純 Rust 書き直し · 17倍軽量 · MIT",
    "micro1": "Claude Code & Codex 0.179.0 実機検証済", "micro2": "5xx 二重課金防止", "micro3": ".magpie-rust.bak バイト単位復元",
    "cSim429": "⚡ 429 切替を再現", "cPoolStat": "5xx 自動再送",
    "bandKicker": "MAGPIE (5.1万★) vs MAGPIE-RUST — 再現可能な実測値",
    "bandSource": "v0.12.2 リリース · v0.5.0 ローカル mock · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "CLI バイナリ (macOS arm64)", "mBinSub": "Magpie CLI 111.1 MiB 比 · DMG 6.1 vs 44.5 MiB",
    "mRamLabel": "常駐メモリ (RSS)", "mRamVs": "アイドル 4.6 MiB · 負荷後 5.6 MiB · GC なし",
    "mLatLabel": "追加レイテンシ (p50)", "mLatVs": "JSON +61 µs · SSE +91 µs · 14.8k req/s",
    "mApkLabel": "スマホ緊急停止 APK", "mApkVs": "オフライン署名済 · クラウド不要 · 即座に 503",
    "uniqueTag": "PURE RUST 独自機能",
    "u1": "5xx 二重課金防止", "u2": "タスク別ループ防止予算 (HTTP 400)", "u3": "スマホ緊急停止 (HTTP 503)", "u4": ".magpie-rust.bak 完全復元", "u5": "Claude Code & Codex 0.179.0 ブリッジ",
    "whyLead": "5.1万スター Magpie の CLI 体験を 1:1 継承しつつ、純 Rust で極限まで軽量化。ループ課金防止とスマホ緊急停止を標準搭載。",
    "cmpDim": "比較項目", "cmpDirect": "直接接続 / 手動管理",
    "cmpBin": "CLI バイナリ (macOS arm64)", "cmpDmg": "デスクトップ DMG (macOS)", "cmpRam": "アイドル / 負荷後 RAM", "cmpLat": "追加 p50 レイテンシ",
    "cmpCli": "1:1 Magpie CLI 互換", "cmp429": "429 自動切替・異プロトコル橋渡し", "cmp5xx": "5xx 二重課金防止",
    "cmpLoop": "タスク別ループ防止予算", "cmpPhone": "スマホ緊急停止", "cmpRestore": "バイト単位の設定復元", "cmpPrivacy": "メモリ内プライバシー保護", "cmpCost": "コスト統計", "cmpUsage": "usage 最小使用量ルーティング",
    "b1Tag": "安全なフェイルオーバー", "b1Title": "429 は即切替、5xx は無断リプレイしない。",
    "b1Desc": "接続エラー・429・402/422 のみ自動切替。曖昧な POST 5xx は Idempotency-Key または --failover-on-5xx 指定時のみ再送。",
    "b2Tag": "1:1 MAGPIE 操作感", "b2Title": "そのまま使えるコマンド体系。",
    "b2Desc": "provider / group / save / use / quota をそのまま継承し、モデル ID も改変せず転送。",
    "b3Tag": "可逆なクライアント接続", "b3Title": ".magpie-rust.bak でバイト単位復元。",
    "b3Desc": "接続前に元ファイルをそのまま退避し、disconnect で元通りに復元します。",
    "b4Tag": "ループ防御 + モバイル遮断", "b4Title": "ループは 400 で遮断、離席中でもスマホから 503 停止。",
    "b4Desc": "重複リクエストや予算超過はローカルで HTTP 400 拒否。LAN HTTPS の PAUSE で新規受付を即座に 503 停止。",
    "starBannerTitle": "429 停止や暴走課金を防げましたか？",
    "starBannerBody": "気に入ったら GitHub で Star をお願いします — MIT・純 Rust・テレメトリゼロ。yetone/magpie に敬意を。"
  },
  "ko": {
    "navDemo": "라이브 데모", "navCompare": "비교", "starCta": "Star", "starHero": "GitHub Star 누르기", "allPlatforms": "모든 플랫폼 ↓",
    "heroOverlineV2": "5.1만★ Magpie 순수 Rust 재작성 · 17배 경량 · MIT",
    "micro1": "Claude Code & Codex 0.179.0 실전 검증", "micro2": "5xx 중복 과금 방지", "micro3": ".magpie-rust.bak 바이트 복원",
    "cSim429": "⚡ 429 전환 시뮬레이션", "cPoolStat": "5xx 자동 재전송",
    "bandKicker": "MAGPIE (5.1만★) vs MAGPIE-RUST — 검증된 수치",
    "bandSource": "v0.12.2 릴리스 · v0.5.0 로컬 mock · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "CLI 바이너리 (macOS arm64)", "mBinSub": "Magpie CLI 111.1 MiB 대비 · DMG 6.1 vs 44.5 MiB",
    "mRamLabel": "상주 메모리 (RSS)", "mRamVs": "유휴 4.6 MiB · 부하 후 5.6 MiB · GC 없음",
    "mLatLabel": "게이트웨이 지연 (p50)", "mLatVs": "JSON +61 µs · SSE +91 µs · 14.8k req/s",
    "mApkLabel": "휴대폰 긴급 정지 APK", "mApkVs": "오프라인 서명 · 클라우드 없음 · 즉시 503",
    "uniqueTag": "순수 RUST 독점 기능",
    "u1": "5xx 중복 과금 방지", "u2": "작업별 루프 방지 예산 (HTTP 400)", "u3": "휴대폰 원탭 긴급 정지 (HTTP 503)", "u4": ".magpie-rust.bak 바이트 복원", "u5": "Claude Code & Codex 0.179.0 브리지",
    "whyLead": "5.1만 스타 Magpie의 일상 CLI 워크플로를 1:1로 계승하면서 순수 Rust로 17배 가볍게, 루프 과금 방지와 휴대폰 긴급 정지까지 담았습니다.",
    "cmpDim": "항목", "cmpDirect": "직접 호출 / 수동 키",
    "cmpBin": "CLI 바이너리 (macOS arm64)", "cmpDmg": "데스크톱 DMG (macOS)", "cmpRam": "유휴 / 부하 후 RAM", "cmpLat": "추가 p50 지연",
    "cmpCli": "1:1 Magpie CLI 워크플로", "cmp429": "429 자동 전환 & 교차 프로토콜", "cmp5xx": "5xx 중복 과금 방지",
    "cmpLoop": "작업별 루프 방지 예산", "cmpPhone": "휴대폰 긴급 정지", "cmpRestore": "바이트 단위 설정 복원", "cmpPrivacy": "메모리 내 프라이버시 마스킹", "cmpCost": "비용 추적", "cmpUsage": "usage 최소 사용량 라우팅",
    "b1Tag": "안전한 페일오버 & 브리지", "b1Title": "429는 즉시 전환, 5xx는 몰래 중복 과금하지 않습니다.",
    "b1Desc": "연결 실패·429·402/422에서만 자동 전환합니다. 모호한 POST 5xx는 Idempotency-Key 또는 --failover-on-5xx를 명시할 때만 재시도합니다.",
    "b2Tag": "1:1 MAGPIE 워크플로", "b2Title": "익숙한 명령어 그대로.",
    "b2Desc": "계정 추가, 그룹 라우팅, 프로파일 저장, quota 조회까지 그대로.",
    "b3Tag": "무손실 연결 & 복원", "b3Title": ".magpie-rust.bak 바이트 단위 복원.",
    "b3Desc": "연결 전 원본 설정을 무손실 백업하고 disconnect 시 바이트 단위로 복구합니다.",
    "b4Tag": "루프 가드레일 + 모바일 차단기", "b4Title": "루프는 400에서 차단, 자리를 비워도 휴대폰으로 503 정지.",
    "b4Desc": "중복 요청과 예산 초과는 로컬에서 HTTP 400으로 막고, LAN HTTPS PAUSE 버튼으로 새 요청을 즉시 503 차단합니다.",
    "starBannerTitle": "429 중단이나 루프 과금을 막아 주었나요?",
    "starBannerBody": "유용했다면 GitHub Star를 눌러 주세요 — MIT 라이선스, 순수 Rust, 텔레메트리 없음. yetone/magpie에 감사드립니다."
  },
  "es": {
    "navDemo": "Demo en vivo", "navCompare": "Comparar", "starCta": "Star", "starHero": "Dar Star en GitHub", "allPlatforms": "Todas las plataformas ↓",
    "heroOverlineV2": "Reescritura en Rust puro de Magpie (51K★) · 17× menor · MIT",
    "micro1": "Verificado con Claude Code y Codex 0.179.0", "micro2": "Sin doble cobro silencioso en 5xx", "micro3": "Restauración byte a byte .magpie-rust.bak",
    "cSim429": "⚡ Simular 429", "cPoolStat": "Reintento 5xx",
    "bandKicker": "MAGPIE (51K★) vs MAGPIE-RUST — DATOS VERIFICADOS",
    "bandSource": "v0.12.2 · mock local v0.5.0 · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "Binario CLI (macOS arm64)", "mBinSub": "vs 111.1 MiB Magpie CLI · DMG 6.1 vs 44.5 MiB",
    "mRamLabel": "Memoria residente (RSS)", "mRamVs": "4.6 MiB reposo · 5.6 MiB carga · sin GC",
    "mLatLabel": "Sobrecarga p50", "mLatVs": "JSON +61 µs · SSE +91 µs · 14.8k req/s",
    "mApkLabel": "APK corte móvil", "mApkVs": "Firmado offline · sin nube · HTTP 503 al instante",
    "uniqueTag": "EXCLUSIVO EN RUST PURO",
    "u1": "Anti-doble-cobro en 5xx", "u2": "Presupuestos anti-bucle (HTTP 400)", "u3": "Corte móvil en un toque (HTTP 503)", "u4": "Restauración exacta .magpie-rust.bak", "u5": "Puentes reales Claude Code & Codex 0.179.0",
    "whyLead": "El flujo CLI 1:1 de Magpie reescrito en Rust puro: 17× más compacto, protección contra bucles y corte móvil instantáneo.",
    "cmpDim": "Dimensión", "cmpDirect": "Claves directas",
    "cmpBin": "Binario CLI (macOS arm64)", "cmpDmg": "Instalador macOS", "cmpRam": "RAM en reposo / carga", "cmpLat": "Latencia p50 añadida",
    "cmpCli": "Flujo CLI 1:1 Magpie", "cmp429": "Failover 429 e inter-protocolo", "cmp5xx": "Protección anti-doble-cobro 5xx",
    "cmpLoop": "Presupuesto anti-bucle por tarea", "cmpPhone": "Interruptor móvil de emergencia", "cmpRestore": "Restauración exacta de configs", "cmpPrivacy": "Anonimización en memoria", "cmpCost": "Seguimiento de costos", "cmpUsage": "Enrutamiento usage (menos usado)",
    "b1Tag": "FAILOVER SEGURO Y PUENTES", "b1Title": "Automático en 429. Nunca cobra doble en 5xx.",
    "b1Desc": "Cambia solo ante errores no procesados (conexión, 429, 402/422). Los 5xx POST ambiguos nunca se reenvían sin Idempotency-Key o --failover-on-5xx.",
    "b2Tag": "FLUJO MAGPIE 1:1", "b2Title": "Tu memoria muscular intacta.",
    "b2Desc": "Añade cuentas, agrupa planes, vincula agentes y guarda perfiles sin deriva de catálogo.",
    "b3Tag": "CABLEADO SIN PÉRDIDAS", "b3Title": "Restauración .magpie-rust.bak byte a byte.",
    "b3Desc": "Copia exacta antes de editar y restauración íntegra al desconectar.",
    "b4Tag": "GUARDARRAÍLES ANTI-BUCLE + MÓVIL", "b4Title": "Frena bucles en 400. Corta todo desde el móvil en 503.",
    "b4Desc": "Bloquea repeticiones y excesos de presupuesto en local (HTTP 400) y pausa nuevas solicitudes por LAN HTTPS (HTTP 503).",
    "starBannerTitle": "¿Te salvó de un 429 o de un bucle descontrolado?",
    "starBannerBody": "Déjanos una ⭐ Star en GitHub — MIT, Rust puro, cero telemetría. Inspirado en yetone/magpie."
  },
  "de": {
    "navDemo": "Live-Demo", "navCompare": "Vergleich", "starCta": "Star", "starHero": "Star auf GitHub", "allPlatforms": "Alle Plattformen ↓",
    "heroOverlineV2": "Reine Rust-Neufassung von Magpie (51K★) · 17× kleiner · MIT",
    "micro1": "Verifiziert mit Claude Code & Codex 0.179.0", "micro2": "Kein stilles 5xx-Doppel-Billing", "micro3": "Bytegenaues .magpie-rust.bak-Restore",
    "cSim429": "⚡ 429 simulieren", "cPoolStat": "5xx-Replay",
    "bandKicker": "MAGPIE (51K★) vs MAGPIE-RUST — VERIFIZIERTE WERTE",
    "bandSource": "v0.12.2 · lokaler Mock v0.5.0 · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "CLI-Binary (macOS arm64)", "mBinSub": "vs. 111.1 MiB Magpie CLI · DMG 6.1 vs. 44.5 MiB",
    "mRamLabel": "Arbeitsspeicher (RSS)", "mRamVs": "4.6 MiB Leerlauf · 5.6 MiB Last · ohne GC",
    "mLatLabel": "Gateway-Overhead (p50)", "mLatVs": "JSON +61 µs · SSE +91 µs · 14.8k req/s",
    "mApkLabel": "Handy-Not-Aus APK", "mApkVs": "Offline signiert · ohne Cloud · sofort HTTP 503",
    "uniqueTag": "EXKLUSIV IN REINEM RUST",
    "u1": "5xx-Schutz vor Doppelabrechnung", "u2": "Task-Anti-Loop-Budgets (HTTP 400)", "u3": "Handy-Not-Aus per Tipp (HTTP 503)", "u4": "Bytegenaues .magpie-rust.bak-Restore", "u5": "Echte Claude Code & Codex 0.179.0 Bridges",
    "whyLead": "Der 1:1-CLI-Workflow des 51K-Sterne-Projekts Magpie — in reinem Rust neu gebaut für 17× kleinere Binaries, Loop-Schutz und Handy-Not-Aus.",
    "cmpDim": "Merkmal", "cmpDirect": "Direkte API-Keys",
    "cmpBin": "CLI-Binary (macOS arm64)", "cmpDmg": "Desktop-Installer (macOS)", "cmpRam": "RAM Leerlauf / Last", "cmpLat": "Zusätzliche p50-Latenz",
    "cmpCli": "1:1 Magpie-CLI-Workflow", "cmp429": "429- & Cross-Protocol-Failover", "cmp5xx": "5xx-Schutz vor Doppelabrechnung",
    "cmpLoop": "Task-Anti-Loop-Budgets", "cmpPhone": "Handy-Not-Aus", "cmpRestore": "Bytegenaues Config-Restore", "cmpPrivacy": "In-Memory-Datenschutz", "cmpCost": "Kostenstatistik", "cmpUsage": "usage-Routing (geringste Nutzung)",
    "b1Tag": "SICHERES FAILOVER & BRIDGES", "b1Title": "Automatisch bei 429. Kein stilles Doppel-Billing bei 5xx.",
    "b1Desc": "Wechselt standardmäßig nur bei sicher unverarbeiteten Fehlern (Verbindung, 429, 402/422). Mehrdeutige POST-5xx erfordern Idempotency-Key oder --failover-on-5xx.",
    "b2Tag": "1:1 MAGPIE-WORKFLOW", "b2Title": "Gewohnte Befehle bleiben.",
    "b2Desc": "Provider, Gruppen, Profile und Quota exakt wie gewohnt — ohne Katalog-Drift.",
    "b3Tag": "VERLUSTFREIE VERDRAHTUNG", "b3Title": "Bytegenaues .magpie-rust.bak-Restore.",
    "b3Desc": "Verlustfreies Backup vor jeder Änderung und exakte Wiederherstellung beim Trennen.",
    "b4Tag": "ANTI-LOOP-SCHUTZ + HANDY-NOT-AUS", "b4Title": "Stoppt Schleifen mit 400. Sperrt alles vom Handy mit 503.",
    "b4Desc": "Duplikate und Budget-Überschreitungen enden lokal mit HTTP 400; per LAN-HTTPS-PAUSE werden neue Anfragen sofort mit HTTP 503 blockiert.",
    "starBannerTitle": "Einen 429-Ausfall oder eine Kostenschleife verhindert?",
    "starBannerBody": "Gib Magpie-Rust einen ⭐ Star auf GitHub — MIT, reines Rust, keine Telemetrie. Inspiriert von yetone/magpie."
  },
  "fr": {
    "navDemo": "Démo en direct", "navCompare": "Comparer", "starCta": "Star", "starHero": "Mettre une Star", "allPlatforms": "Toutes plateformes ↓",
    "heroOverlineV2": "Réécriture Rust pur de Magpie (51K★) · 17× plus léger · MIT",
    "micro1": "Vérifié sur Claude Code & Codex 0.179.0", "micro2": "Anti-double-facturation 5xx", "micro3": "Restauration .magpie-rust.bak à l’octet près",
    "cSim429": "⚡ Simuler 429", "cPoolStat": "Rejeu 5xx",
    "bandKicker": "MAGPIE (51K★) vs MAGPIE-RUST — CHIFFRES VÉRIFIÉS",
    "bandSource": "v0.12.2 · mock local v0.5.0 · yetone/magpie v0.1.7254 ↗",
    "mBinLabel": "Binaire CLI (macOS arm64)", "mBinSub": "vs 111.1 MiB Magpie CLI · DMG 6.1 vs 44.5 MiB",
    "mRamLabel": "Mémoire résidente (RSS)", "mRamVs": "4.6 MiB repos · 5.6 MiB charge · sans GC",
    "mLatLabel": "Surcoût p50", "mLatVs": "JSON +61 µs · SSE +91 µs · 14.8k req/s",
    "mApkLabel": "APK coupe-circuit mobile", "mApkVs": "Signé hors ligne · sans cloud · HTTP 503 immédiat",
    "uniqueTag": "EXCLUSIF EN RUST PUR",
    "u1": "Anti-double-facturation 5xx", "u2": "Budgets anti-boucle (HTTP 400)", "u3": "Coupe-circuit mobile (HTTP 503)", "u4": "Restauration exacte .magpie-rust.bak", "u5": "Ponts réels Claude Code & Codex 0.179.0",
    "whyLead": "Le workflow CLI 1:1 de Magpie réécrit en Rust pur : 17× plus léger, garde-fous anti-boucles et arrêt d’urgence sur téléphone.",
    "cmpDim": "Critère", "cmpDirect": "Clés directes",
    "cmpBin": "Binaire CLI (macOS arm64)", "cmpDmg": "Installeur macOS", "cmpRam": "RAM repos / charge", "cmpLat": "Latence p50 ajoutée",
    "cmpCli": "Workflow CLI 1:1 Magpie", "cmp429": "Bascule 429 & inter-protocoles", "cmp5xx": "Protection anti-double-facturation 5xx",
    "cmpLoop": "Budgets anti-boucle par tâche", "cmpPhone": "Arrêt d’urgence mobile", "cmpRestore": "Restauration à l’octet près", "cmpPrivacy": "Anonymisation en mémoire", "cmpCost": "Suivi des coûts", "cmpUsage": "Routage usage (moins utilisé)",
    "b1Tag": "BASCULE SÛRE & PONTS", "b1Title": "Automatique sur 429. Zéro double facturation silencieuse sur 5xx.",
    "b1Desc": "Bascule uniquement sur échec garanti non traité (connexion, 429, 402/422). Les 5xx POST ambigus exigent Idempotency-Key ou --failover-on-5xx.",
    "b2Tag": "WORKFLOW MAGPIE 1:1", "b2Title": "Vos réflexes intacts.",
    "b2Desc": "Fournisseurs, groupes, profils et quota sans dérive de catalogue.",
    "b3Tag": "CÂBLAGE SANS PERTE", "b3Title": "Restauration .magpie-rust.bak exacte.",
    "b3Desc": "Sauvegarde fidèle avant modification et restauration bit à bit à la déconnexion.",
    "b4Tag": "GARDE-FOUS + COUPE-CIRCUIT MOBILE", "b4Title": "Stoppe les boucles en 400. Coupe tout depuis le mobile en 503.",
    "b4Desc": "Doublons et dépassements stoppés localement en HTTP 400 ; bouton PAUSE LAN HTTPS pour bloquer les nouvelles requêtes en HTTP 503.",
    "starBannerTitle": "Un blocage 429 ou une boucle évités ?",
    "starBannerBody": "Ajoutez une ⭐ Star sur GitHub — licence MIT, Rust pur, zéro télémétrie. Inspiré par yetone/magpie."
  }
};
for (const [lang, extra] of Object.entries(v2Strings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
const v072Strings = {
  "en": {
    "heroOverlineV2": "6.7 MiB seatbelt for API keys · 17× smaller · MIT",
    "heroTitle": "No 2 AM 429s. No runaway bills.",
    "pageTitle": "Magpie-Rust · 6.7 MiB seatbelt for API-key coding agents",
    "heroTagline": "The 6.7 MiB seatbelt for API-key coding agents.",
    "headline": "2 AM: Claude Code hits a 429 and freezes — or a looping agent burns through your API bill overnight. Built for API keys, key-based coding plans (GLM, Kimi, DeepSeek), and local models — plus same-agent subscription passthrough (no cross-agent OAuth sharing): 429 auto-failover, cross-protocol failover, zero 5xx double-billing, per-task anti-loop budgets, a phone kill-switch, and byte-exact .magpie-rust.bak restore.",
    "micro1": "API keys, coding plans & local models",
    "micro2": "Zero silent 5xx double-billing",
    "micro3": ".magpie-rust.bak byte-exact restore",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — VERIFIED NUMBERS",
    "bandSource": "v0.12.2 release assets · v0.5.0 local mock baseline · yetone/magpie v0.1.7254 ↗",
    "u4": "Byte-Exact .magpie-rust.bak Restore",
    "whyTitle": "Honest comparison",
    "whyLead": "Use yetone/magpie if you want to sign in with ChatGPT Pro / Claude Max subscriptions. Use Magpie-Rust if you run API keys, coding plans (GLM, Kimi, DeepSeek), or local models and want a 6.7 MiB seatbelt against 429 stalls and runaway bills.",
    "cmpSub": "Subscription sign-in (ChatGPT Pro / Claude Max)",
    "cmpSubOurs": "Subscription passthrough (same agent keeps its own subscription + seatbelt + 429 API-key fallback; no cross-agent OAuth sharing due to ToS)",
    "cmpSubMagpie": "Cross-agent subscription sharing",
    "cmpCli": "Magpie-style CLI commands",
    "cmpWho": "Who it’s for",
    "cmpWhoOurs": "API-key, coding-plan (GLM / Kimi / DeepSeek), & local-model users wanting a tiny seatbelt",
    "cmpWhoMagpie": "Users pooling logged-in ChatGPT Pro / Claude Max / Copilot subscriptions",
    "cmpWhoDirect": "Single key, low-volume manual runs",
    "b2Tag": "MAGPIE-STYLE COMMANDS",
    "b2Title": "Familiar CLI, zero bloat.",
    "b2Desc": "Add API-key accounts or local models, group them, bind any agent, save profiles, and inspect token usage — zero catalog drift.",
    "b3Title": "Byte-exact .magpie-rust.bak restore.",
    "b3Desc": "Before touching Claude Code, Codex, or OpenCode configs, Magpie-Rust writes a lossless backup and marker. Disconnect restores the exact original bytes — or warns if you edited the file yourself.",
    "b4Desc": "Identical retries inside the duplicate window and tasks exceeding X-Magpie-Task-Id request or byte caps stop locally with HTTP 400 before the upstream ever sees them. Away from your desk? Tap PAUSE over LAN HTTPS to reject new requests with HTTP 503 while in-flight turns finish.",
    "artifacts": "macOS verified install (no browser quarantine): curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- --desktop v0.12.2. Browser DMG (ad-hoc signed, not notarized): on macOS 15+, approve once in System Settings → Privacy & Security → Open Anyway.",
    "installer": "Install via Homebrew (brew install wnzai/tap/magpie-rust) or the script (verifies v0.12.2 .sha256 into ~/.local/bin; add --desktop on macOS).",
    "desktopStartSub": "Pick your OS to download Magpie-Rust Desktop v0.12.2 or install via Homebrew / install.sh --desktop.",
    "osMetaMac": "Verified install: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- --desktop v0.12.2 · Browser DMG (macOS 15+): System Settings → Privacy & Security → Open Anyway.",
    "osMetaWin": "v0.12.2 unsigned installer (.exe and CLI .zip also on Releases) · Verify with Get-FileHash.",
    "osMetaLinux": "v0.12.2 AppImage (.deb and CLI .tar.gz also on Releases) · Verify SHA256SUMS.txt.",
    "caps": "Limit body bytes per request and total bytes and requests per X-Magpie-Task-Id. HTTP 400 names the flag to change in error.message and includes reason, estimate and limit.",
    "wiring": "Desktop and the CLI use the same endpoint overrides. Close clients first. Connect backs up each file to .magpie-rust.bak and writes a .magpie-rust.json marker. Disconnect restores original bytes or removes a newly created file. Doctor checks the port, TCP latency and client wiring.",
    "starBannerBody": "Star Magpie-Rust on GitHub — MIT licensed, pure Rust, zero telemetry. Independent project; not affiliated with yetone/magpie.",
    "footer": "Independent open-source project; not affiliated with or endorsed by yetone/magpie. No external fonts, trackers, or third-party scripts."
  },
  "zh-CN": {
    "heroOverlineV2": "给 API Key 用户的 6.7 MiB 安全带 · 体积小 17 倍 · MIT",
    "heroTitle": "凌晨 2 点不撞 429，死循环不烧账单。",
    "pageTitle": "Magpie-Rust · 给 API Key 编程代理的 6.7 MiB 安全带",
    "heroTagline": "给 API Key、coding plan 与本地模型用户的 6.7 MiB 安全带。",
    "headline": "凌晨 2 点 Claude Code 撞上 429 卡死，或者 Agent 死循环一夜烧干账单。Magpie-Rust 专为 API Key、按 Key 计费的 coding plan（GLM、Kimi、DeepSeek 等）和本地模型打造，支持同 Agent 订阅透传（不做跨 Agent 共享 OAuth）：429 自动换号、跨协议故障转移、5xx 默认不重复计费、按任务防死循环预算、手机一键急停，以及 .magpie-rust.bak 配置逐字节还原。",
    "micro1": "专为 API Key / coding plan / 本地模型",
    "micro2": "5xx 默认防重复计费",
    "micro3": ".magpie-rust.bak 配置逐字节还原",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — 诚实对比与实测数据",
    "bandSource": "v0.12.2 发行包 · v0.5.0 本机 mock 实测 · yetone/magpie v0.1.7254 ↗",
    "u4": ".magpie-rust.bak 逐字节还原",
    "whyTitle": "诚实对比：该选哪一个？",
    "whyLead": "想聚合已登录的 ChatGPT Pro / Claude Max 订阅，请直接用原版 yetone/magpie；如果你用的是 API Key、按 Key 卖的 coding plan（GLM、Kimi、DeepSeek）或本地模型，Magpie-Rust 是你的 6.7 MiB 安全带。",
    "cmpSub": "订阅登录（ChatGPT Pro / Claude Max）",
    "cmpSubOurs": "订阅透传（同一 Agent 自己的订阅照常用，叠加安全带与 429 换 Key；出于服务条款不做跨 Agent 共享）",
    "cmpSubMagpie": "跨 Agent 共享订阅",
    "cmpCli": "对齐 Magpie 的命令写法",
    "cmpWho": "适用人群（Who it’s for）",
    "cmpWhoOurs": "用 API Key / coding plan（GLM、Kimi、DeepSeek）/ 本地模型、想要防 429 断档与防烧账单安全带的用户",
    "cmpWhoMagpie": "想复用已登录 ChatGPT Pro / Claude Max / Copilot 订阅的用户",
    "cmpWhoDirect": "单个 Key、低频手动调用",
    "b2Tag": "对齐 MAGPIE 命令写法",
    "b2Title": "命令顺手，零多余包袱。",
    "b2Desc": "添加 API Key 账号或本地模型、建故障转移组、绑定任意 Agent、保存场景、查看用量台账——原样转发模型 ID，零目录漂移。",
    "b3Title": ".magpie-rust.bak 逐字节无损还原。",
    "b3Desc": "修改配置前先写无损备份与标记文件，断开时逐字节恢复原貌；若你手动改过文件则会先提醒而不覆盖。",
    "b4Desc": "重复窗口内的相同重试或超出 X-Magpie-Task-Id 配额的请求直接在本地返回 HTTP 400，上游根本收不到。离开工位也能通过局域网 HTTPS 一键 PAUSE，新请求即刻 503、进行中对话平滑收尾。",
    "artifacts": "macOS 校验一键装（无浏览器隔离）：curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- --desktop v0.12.2。浏览器下载的 DMG 已 ad-hoc 签名：macOS 15+ 请前往 系统设置 → 隐私与安全性 → 仍要打开。",
    "installer": "支持 Homebrew（brew install wnzai/tap/magpie-rust）或脚本安装（校验 v0.12.2 的 .sha256；macOS 加 --desktop 免隔离装桌面端）。",
    "desktopStartSub": "按系统下载 Magpie-Rust Desktop v0.12.2，或在 macOS 直接用 install.sh --desktop 免隔离安装。",
    "osMetaMac": "校验一键装：curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- --desktop v0.12.2 · 浏览器 DMG（macOS 15+）：系统设置 → 隐私与安全性 → 仍要打开。",
    "osMetaWin": "v0.12.2 未签名安装包（Releases 另含 .exe 与 CLI .zip）· 请用 Get-FileHash 校验。",
    "osMetaLinux": "v0.12.2 AppImage（Releases 另含 .deb 与 CLI .tar.gz）· 请核对 SHA256SUMS.txt。",
    "caps": "限制单次请求体字节数，按 X-Magpie-Task-Id限制累计字节数和请求数。HTTP 400 的 error.message 指出需调整的参数。",
    "wiring": "桌面端和 CLI 共用接线逻辑。先关闭客户端。接入时逐文件备份到 .magpie-rust.bak 并写入 .magpie-rust.json 标记。断开时原样还原或删除新建文件。doctor 输出易读检查清单。",
    "starBannerBody": "欢迎到 GitHub 点个 Star 支持——MIT 开源、纯 Rust、零遥测。独立项目，与 yetone/magpie 无隶属关系。",
    "footer": "独立开源项目，与 yetone/magpie 无隶属关系。不使用外部字体、外部脚本或跟踪器。"
  },
  "zh-TW": {
    "heroOverlineV2": "給 API Key 用戶的 6.7 MiB 安全帶 · 體積小 17 倍 · MIT",
    "heroTitle": "凌晨 2 點不撞 429，迴圈不燒帳單。",
    "pageTitle": "Magpie-Rust · 給 API Key 程式代理的 6.7 MiB 安全帶",
    "heroTagline": "給 API Key、coding plan 與本機模型用戶的 6.7 MiB 安全帶。",
    "headline": "凌晨 2 點 Claude Code 撞上 429 卡死，或 Agent 無限迴圈一夜燒光帳單。Magpie-Rust 專為 API Key、按 Key 計費的 coding plan（GLM、Kimi、DeepSeek 等）與本機模型打造，支援同 Agent 訂閱透傳（不做跨 Agent 共享 OAuth）：429 自動換號、跨協定故障轉移、5xx 預設不重複計費、按任務防迴圈預算、手機一鍵急停與 .magpie-rust.bak 逐位元組還原。",
    "micro1": "專為 API Key / coding plan / 本機模型",
    "micro3": ".magpie-rust.bak 設定逐位元組還原",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — 誠實對比與實測數據",
    "bandSource": "v0.12.2 發行檔 · v0.5.0 本機 mock 實測 · yetone/magpie v0.1.7254 ↗",
    "u4": ".magpie-rust.bak 逐位元組還原",
    "whyTitle": "誠實對比：該選哪一個？",
    "whyLead": "想聚合已登入的 ChatGPT Pro / Claude Max 訂閱，請使用原版 yetone/magpie；如果你使用 API Key、coding plan（GLM、Kimi、DeepSeek）或本機模型，Magpie-Rust 是你的 6.7 MiB 安全帶。",
    "cmpSub": "訂閱登入（ChatGPT Pro / Claude Max）",
    "cmpSubOurs": "訂閱透傳（同一 Agent 自己的訂閱照常用，疊加安全帶與 429 換 Key；出於服務條款不做跨 Agent 共享）",
    "cmpSubMagpie": "跨 Agent 共享訂閱",
    "cmpCli": "對齊 Magpie 指令寫法",
    "cmpWho": "適用族群（Who it’s for）",
    "cmpWhoOurs": "使用 API Key / coding plan（GLM、Kimi、DeepSeek）/ 本機模型、需要防 429 與防燒帳單安全帶的用戶",
    "cmpWhoMagpie": "想聚合已登入 ChatGPT Pro / Claude Max / Copilot 訂閱的用戶",
    "cmpWhoDirect": "單一 Key、低頻手動呼叫",
    "b2Tag": "對齊 MAGPIE 指令寫法",
    "b2Title": "指令順手，零多餘負擔。",
    "b3Title": ".magpie-rust.bak 逐位元組還原。",
    "b3Desc": "修改用戶端設定前先寫無損備份，斷開時逐位元組還原原貌。",
    "b4Desc": "重複請求與超出 X-Magpie-Task-Id 配額的任務本機返回 HTTP 400，遠端區網 HTTPS 一鍵 PAUSE 回傳 HTTP 503。",
    "artifacts": "macOS DMG 採 ad-hoc 簽署（codesign --verify --deep --strict 通過），未經 Apple 公證。建議用 install.sh --desktop 校驗安裝，或在 macOS 15+ 前往 系統設定 → 隱私權與安全性 → 強制打開。",
    "installer": "支援 Homebrew（brew install wnzai/tap/magpie-rust）或安裝腳本（驗證 v0.12.2 的 .sha256 到 ~/.local/bin）。",
    "desktopStartSub": "按系統下載 Magpie-Rust Desktop v0.12.2 或使用 Homebrew / CLI，接入用戶端前先於本機驗證。",
    "osMetaMac": "v0.12.2 ad-hoc 簽署 DMG · 建議用 install.sh --desktop，或於 macOS 15+ 系統設定 → 隱私權與安全性 → 強制打開。",
    "osMetaWin": "v0.12.2 未簽署安裝檔（Releases 另含 .exe 與 CLI .zip）· 請用 Get-FileHash 驗證。",
    "osMetaLinux": "v0.12.2 AppImage（Releases 另含 .deb 與 CLI .tar.gz）· 請核對 SHA256SUMS.txt。",
    "caps": "限制單次請求本文位元組數，按 X-Magpie-Task-Id限制累計位元組數和請求數。",
    "wiring": "桌面版與 CLI 共用連線設定。接入時備份為 .magpie-rust.bak 並寫入 .magpie-rust.json 標記。中斷時逐位元組還原。",
    "starBannerBody": "歡迎到 GitHub 點個 Star 支持——MIT 開源、純 Rust、零遙測。獨立專案，與 yetone/magpie 無隸屬關係。",
    "footer": "獨立開源專案，與 yetone/magpie 無隸屬關係。不使用外部字型、外部腳本或追蹤器。"
  },
  "ja": {
    "heroOverlineV2": "API キー利用者向けの 6.7 MiB シートベルト · 17倍軽量 · MIT",
    "heroTitle": "深夜 2 時の 429 停止も、暴走課金も止める。",
    "pageTitle": "Magpie-Rust · API キー開発エージェント用 6.7 MiB 安全ベルト",
    "heroTagline": "API キー・コーディングプラン・ローカルモデル用の 6.7 MiB 安全ベルト。",
    "headline": "深夜 2 時に Claude Code が 429 で止まる、あるいはエージェントの無限ループが一晩で請求を焼き尽くす。Magpie-Rust は API キー、キー型コーディングプラン（GLM・Kimi・DeepSeek など）、ローカルモデルに加え、同一エージェントのサブスク透過に対応（クロスエージェントの OAuth 共有は非対応）：429 自動切替、クロスプロトコル切替、5xx 二重課金防止、タスク別ループ防止予算、スマホ緊急停止、.magpie-rust.bak バイト単位復元。",
    "micro1": "API キー・コーディングプラン・ローカルモデル専用",
    "micro3": ".magpie-rust.bak バイト単位復元",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — 正直な比較と実測値",
    "bandSource": "v0.12.2 リリース · v0.5.0 ローカル mock · yetone/magpie v0.1.7254 ↗",
    "u4": ".magpie-rust.bak 完全復元",
    "whyTitle": "正直な比較：どちらを選ぶべきか",
    "whyLead": "ログイン済みの ChatGPT Pro / Claude Max サブスクリプションを束ねたい場合は本家 yetone/magpie を使ってください。API キー・コーディングプラン・ローカルモデルを使うなら、Magpie-Rust が 6.7 MiB のシートベルトになります。",
    "cmpSub": "サブスクログイン（ChatGPT Pro / Claude Max）",
    "cmpSubOurs": "サブスク透過（同一エージェント自身のサブスク＋安全ベルト＋429 キー切替；規約遵守のためクロスエージェント共有なし）",
    "cmpSubMagpie": "クロスエージェント共有",
    "cmpCli": "Magpie 風 CLI コマンド",
    "cmpWho": "向いている人（Who it’s for）",
    "cmpWhoOurs": "API キー・GLM/Kimi/DeepSeek プラン・ローカルモデルで 429 停止と暴走課金を防ぎたい開発者",
    "cmpWhoMagpie": "ChatGPT Pro / Claude Max / Copilot のサブスクを束ねたい人",
    "cmpWhoDirect": "単一キーの手動利用",
    "b2Tag": "MAGPIE 風のコマンド体系",
    "b2Title": "慣れた操作感、余計な肥大化なし。",
    "b3Title": ".magpie-rust.bak でバイト単位復元。",
    "b3Desc": "接続前に元ファイルを退避し、disconnect で元通りに復元します。",
    "b4Desc": "重複リクエストや X-Magpie-Task-Id 超過はローカルで HTTP 400 拒否。LAN HTTPS の PAUSE で新規受付を即座に 503 停止。",
    "artifacts": "macOS DMG は ad-hoc 署名済み（codesign --verify --deep --strict 通過・Apple 公証なし）。install.sh --desktop での検証導入、または macOS 15 以降は システム設定 → プライバシーとセキュリティ → このまま開く から許可してください。",
    "installer": "Homebrew（brew install wnzai/tap/magpie-rust）またはインストールスクリプト（v0.12.2 の .sha256 を検証し ~/.local/bin へ導入）。",
    "desktopStartSub": "OS を選んで Magpie-Rust Desktop v0.12.2 または Homebrew / CLI を導入し、接続前にローカルで確認してください。",
    "osMetaMac": "v0.12.2 ad-hoc 署名 DMG · install.sh --desktop 推奨、または macOS 15+ システム設定 → プライバシーとセキュリティ → このまま開く。",
    "osMetaWin": "v0.12.2 未署名インストーラー（Releases に .exe / CLI .zip あり）· Get-FileHash で検証。",
    "osMetaLinux": "v0.12.2 AppImage（Releases に .deb / CLI .tar.gz あり）· SHA256SUMS.txt で検証。",
    "caps": "本文のバイト数をリクエストごとに、合計バイト数と回数を X-Magpie-Task-Idごとに制限します。",
    "wiring": "接続前に各設定を .magpie-rust.bak へ退避し .magpie-rust.json マーカーを書き込みます。",
    "starBannerBody": "気に入ったら GitHub で Star を — MIT・純 Rust・テレメトリゼロ。yetone/magpie とは無関係の独立プロジェクトです。",
    "footer": "独立したオープンソースプロジェクトであり、yetone/magpie とは提携・関連ありません。外部フォント・トラッカー不使用。"
  },
  "ko": {
    "heroOverlineV2": "API 키 사용자를 위한 6.7 MiB 안전벨트 · 17배 경량 · MIT",
    "heroTitle": "새벽 2시 429 멈춤도, 루프 폭주 과금도 차단.",
    "pageTitle": "Magpie-Rust · API 키 코딩 에이전트용 6.7 MiB 안전벨트",
    "heroTagline": "API 키·코딩 플랜·로컬 모델 사용자를 위한 6.7 MiB 안전벨트.",
    "headline": "새벽 2시에 Claude Code가 429로 멈추거나 에이전트 무한 루프가 밤새 API 요금을 태워 버리는 문제를 막습니다. API 키, 키 기반 코딩 플랜(GLM·Kimi·DeepSeek 등), 로컬 모델은 물론 동일 에이전트 구독 패스스루를 지원합니다(에이전트 간 OAuth 공유 미지원): 429 자동 전환, 교차 프로토콜 페일오버, 5xx 중복 과금 방지, 작업별 루프 방지 예산, 휴대폰 원탭 정지, .magpie-rust.bak 바이트 복원.",
    "micro1": "API 키 · 코딩 플랜 · 로컬 모델 전용",
    "micro3": ".magpie-rust.bak 바이트 복원",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — 솔직한 비교와 검증 수치",
    "bandSource": "v0.12.2 릴리스 · v0.5.0 로컬 mock · yetone/magpie v0.1.7254 ↗",
    "u4": ".magpie-rust.bak 바이트 복원",
    "whyTitle": "솔직한 비교: 무엇을 선택할까요?",
    "whyLead": "로그인된 ChatGPT Pro / Claude Max 구독을 묶어 쓰려면 원본 yetone/magpie를 사용하세요. API 키·코딩 플랜(GLM·Kimi·DeepSeek)·로컬 모델을 쓴다면 Magpie-Rust가 6.7 MiB 안전벨트가 됩니다.",
    "cmpSub": "구독 로그인 (ChatGPT Pro / Claude Max)",
    "cmpSubOurs": "구독 패스스루 (동일 에이전트 자체 구독 그대로 사용 + 안전벨트 + 429 API 키 폴백; 약관상 에이전트 간 공유 미지원)",
    "cmpSubMagpie": "에이전트 간 구독 공유",
    "cmpCli": "Magpie 스타일 CLI 명령어",
    "cmpWho": "추천 대상 (Who it’s for)",
    "cmpWhoOurs": "API 키·코딩 플랜(GLM/Kimi/DeepSeek)·로컬 모델로 429 중단과 폭주 과금을 막고 싶은 개발자",
    "cmpWhoMagpie": "ChatGPT Pro / Claude Max / Copilot 구독을 묶어 쓰고 싶은 사용자",
    "cmpWhoDirect": "단일 키, 소량 수동 실행",
    "b2Tag": "MAGPIE 스타일 명령어",
    "b2Title": "익숙한 CLI, 불필요한 비대화 없음.",
    "b3Title": ".magpie-rust.bak 바이트 단위 복원.",
    "b3Desc": "연결 전 원본 설정을 무손실 백업하고 disconnect 시 바이트 단위로 복구합니다.",
    "b4Desc": "중복 요청과 X-Magpie-Task-Id 예산 초과는 로컬에서 HTTP 400으로 막고, LAN HTTPS PAUSE 버튼으로 새 요청을 즉시 503 차단합니다.",
    "artifacts": "macOS DMG는 ad-hoc 서명됨(codesign --verify --deep --strict 통과, Apple 공증 미적용). install.sh --desktop 검증 설치를 권장하며, 브라우저 DMG는 macOS 15+에서 시스템 설정 → 개인정보 보호 및 보안 → 확인 없이 열기를 사용하세요.",
    "installer": "Homebrew(brew install wnzai/tap/magpie-rust) 또는 스크립트(v0.12.2 .sha256 검증 후 ~/.local/bin 설치).",
    "desktopStartSub": "OS에 맞는 Magpie-Rust Desktop v0.12.2 또는 Homebrew / CLI를 설치하고 로컬에서 먼저 확인하세요.",
    "osMetaMac": "v0.12.2 ad-hoc 서명 DMG · install.sh --desktop 권장 · macOS 15+: 시스템 설정 → 개인정보 보호 및 보안 → 확인 없이 열기.",
    "osMetaWin": "v0.12.2 미서명 설치 파일(Releases에 .exe / CLI .zip 포함) · Get-FileHash 검증.",
    "osMetaLinux": "v0.12.2 AppImage(Releases에 .deb / CLI .tar.gz 포함) · SHA256SUMS.txt 검증.",
    "caps": "요청별 바이트와 X-Magpie-Task-Id별 누적 바이트·횟수를 제한합니다.",
    "wiring": "연결 시 .magpie-rust.bak 백업과 .magpie-rust.json 마커를 생성합니다.",
    "starBannerBody": "유용했다면 GitHub Star를 눌러 주세요 — MIT 라이선스, 순수 Rust, 텔레메트리 없음. yetone/magpie와 무관한 독립 프로젝트입니다.",
    "footer": "독립 오픈소스 프로젝트이며 yetone/magpie와 제휴 관계가 없습니다. 외부 글꼴·추적기 없음."
  },
  "es": {
    "heroOverlineV2": "Cinturón de 6.7 MiB para claves API · 17× menor · MIT",
    "heroTitle": "Sin bloqueos 429 a las 2 AM ni facturas desbocadas.",
    "pageTitle": "Magpie-Rust · Cinturón de 6.7 MiB para agentes con API",
    "heroTagline": "El cinturón de seguridad de 6.7 MiB para agentes con API keys.",
    "headline": "2 AM: Claude Code choca con un 429 y se congela, o un agente en bucle quema tu factura toda la noche. Hecho para claves API, planes de código por clave (GLM, Kimi, DeepSeek) y modelos locales, además de passthrough de suscripción en el mismo agente (sin compartir OAuth entre agentes): failover automático en 429 y entre protocolos, cero doble cobro en 5xx, presupuestos anti-bucle, corte móvil y restauración .magpie-rust.bak.",
    "micro1": "Claves API, planes coding y modelos locales",
    "micro3": "Restauración byte a byte .magpie-rust.bak",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — COMPARACIÓN HONESTA",
    "bandSource": "v0.12.2 · mock local v0.5.0 · yetone/magpie v0.1.7254 ↗",
    "u4": "Restauración exacta .magpie-rust.bak",
    "whyTitle": "Comparación honesta",
    "whyLead": "Usa yetone/magpie si quieres iniciar sesión con suscripciones de ChatGPT Pro / Claude Max. Usa Magpie-Rust si trabajas con claves API, planes coding (GLM, Kimi, DeepSeek) o modelos locales y buscas un cinturón de 6.7 MiB contra 429 y bucles.",
    "cmpSub": "Inicio de sesión con suscripción (ChatGPT Pro / Claude Max)",
    "cmpSubOurs": "Passthrough de suscripción (el mismo agente mantiene su propia suscripción + cinturón + fallback 429 a API key; sin compartir OAuth por ToS)",
    "cmpSubMagpie": "Compartir suscripción entre agentes",
    "cmpCli": "Comandos CLI estilo Magpie",
    "cmpWho": "Para quién es (Who it’s for)",
    "cmpWhoOurs": "Usuarios de claves API, planes coding y modelos locales que quieren un cinturón ligero contra 429 y facturas descontroladas",
    "cmpWhoMagpie": "Usuarios que agrupan suscripciones iniciadas de ChatGPT Pro / Claude Max / Copilot",
    "cmpWhoDirect": "Clave única, uso manual ocasional",
    "b2Tag": "COMANDOS ESTILO MAGPIE",
    "b2Title": "CLI familiar, cero peso extra.",
    "b3Title": "Restauración .magpie-rust.bak byte a byte.",
    "b3Desc": "Copia exacta antes de editar y restauración íntegra al desconectar.",
    "b4Desc": "Bloquea repeticiones y excesos de X-Magpie-Task-Id en local (HTTP 400) y pausa nuevas solicitudes por LAN HTTPS (HTTP 503).",
    "artifacts": "El DMG de macOS lleva firma ad-hoc (codesign --verify --deep --strict pasa), sin notarización de Apple. Usa install.sh --desktop o en macOS 15+ autorízalo en Ajustes del Sistema → Privacidad y seguridad → Abrir de todos modos.",
    "installer": "Instala con Homebrew (brew install wnzai/tap/magpie-rust) o con el script (verifica v0.12.2 .sha256 en ~/.local/bin).",
    "desktopStartSub": "Descarga Magpie-Rust Desktop v0.12.2 o usa Homebrew / CLI. Verifica la pasarela en local antes de conectar clientes.",
    "osMetaMac": "v0.12.2 DMG firmado ad-hoc · Usa install.sh --desktop o en macOS 15+ Ajustes del Sistema → Privacidad y seguridad → Abrir de todos modos.",
    "osMetaWin": "v0.12.2 instalador sin firmar (.exe y CLI .zip en Releases) · Verifica con Get-FileHash.",
    "osMetaLinux": "v0.12.2 AppImage (.deb y CLI .tar.gz en Releases) · Verifica SHA256SUMS.txt.",
    "caps": "Limita bytes por solicitud y totales por X-Magpie-Task-Id.",
    "wiring": "Cada conexión respalda en .magpie-rust.bak y .magpie-rust.json.",
    "starBannerBody": "Déjanos una ⭐ Star en GitHub — MIT, Rust puro, cero telemetría. Proyecto independiente, sin afiliación con yetone/magpie.",
    "footer": "Proyecto independiente de código abierto; sin afiliación con yetone/magpie. Sin fuentes externas ni rastreadores."
  },
  "de": {
    "heroOverlineV2": "6.7-MiB-Sicherheitsgurt für API-Keys · 17× kleiner · MIT",
    "heroTitle": "Kein 429-Stopp um 2 Uhr. Keine Kosten-Schleifen.",
    "pageTitle": "Magpie-Rust · 6.7-MiB-Schutzgurt für API-Coding-Agenten",
    "heroTagline": "Der 6.7-MiB-Sicherheitsgurt für API-Key-Coding-Agenten.",
    "headline": "2 Uhr nachts: Claude Code bleibt an einem 429 hängen — oder eine Agenten-Schleife verbrennt über Nacht deine Rechnung. Gebaut für API-Keys, Key-basierte Coding-Plans (GLM, Kimi, DeepSeek) und lokale Modelle — plus Same-Agent-Abo-Passthrough (kein agentenübergreifendes OAuth-Sharing): 429-Auto-Failover, Cross-Protocol-Failover, kein 5xx-Doppel-Billing, Task-Budgets, Handy-Not-Aus und bytegenaues .magpie-rust.bak-Restore.",
    "micro1": "API-Keys, Coding-Plans & lokale Modelle",
    "micro3": "Bytegenaues .magpie-rust.bak-Restore",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — EHRLICHER VERGLEICH",
    "bandSource": "v0.12.2 · lokaler Mock v0.5.0 · yetone/magpie v0.1.7254 ↗",
    "u4": "Bytegenaues .magpie-rust.bak-Restore",
    "whyTitle": "Ehrlicher Vergleich",
    "whyLead": "Nutze yetone/magpie, wenn du dich mit ChatGPT Pro / Claude Max Abos anmelden willst. Nutze Magpie-Rust für API-Keys, Coding-Plans (GLM, Kimi, DeepSeek) und lokale Modelle als 6.7-MiB-Sicherheitsgurt gegen 429 und Kostenschleifen.",
    "cmpSub": "Abo-Anmeldung (ChatGPT Pro / Claude Max)",
    "cmpSubOurs": "Abo-Passthrough (derselbe Agent nutzt sein eigenes Abo + Gurt + 429-Fallback auf API-Key; kein OAuth-Sharing wegen ToS)",
    "cmpSubMagpie": "Abo-Sharing über Agenten",
    "cmpCli": "CLI-Befehle im Magpie-Stil",
    "cmpWho": "Für wen gedacht (Who it’s for)",
    "cmpWhoOurs": "API-Key-, Coding-Plan- & Local-Model-Nutzer, die einen winzigen Gurt gegen 429-Stopps und Kostenschleifen wollen",
    "cmpWhoMagpie": "Nutzer, die eingeloggte ChatGPT Pro / Claude Max / Copilot Abos bündeln",
    "cmpWhoDirect": "Einzelner Key, manuelle Nutzung",
    "b2Tag": "MAGPIE-STIL BEFEHLE",
    "b2Title": "Vertraute CLI, ohne Ballast.",
    "b3Title": "Bytegenaues .magpie-rust.bak-Restore.",
    "b3Desc": "Verlustfreies Backup vor jeder Änderung und exakte Wiederherstellung beim Trennen.",
    "b4Desc": "Duplikate und X-Magpie-Task-Id-Überschreitungen enden lokal mit HTTP 400; per LAN-HTTPS-PAUSE werden neue Anfragen sofort mit HTTP 503 blockiert.",
    "artifacts": "Das macOS-DMG ist ad-hoc signiert (codesign --verify --deep --strict besteht), nicht von Apple notarisiert. Nutze install.sh --desktop oder gib es unter macOS 15+ in Systemeinstellungen → Datenschutz & Sicherheit → Dennoch öffnen frei.",
    "installer": "Via Homebrew (brew install wnzai/tap/magpie-rust) oder Skript (prüft v0.12.2 .sha256 nach ~/.local/bin).",
    "desktopStartSub": "Lade Magpie-Rust Desktop v0.12.2 oder nutze Homebrew / CLI. Prüfe das Gateway lokal vor dem Verbinden.",
    "osMetaMac": "v0.12.2 ad-hoc signiertes DMG · Nutze install.sh --desktop oder macOS 15+ Systemeinstellungen → Datenschutz & Sicherheit → Dennoch öffnen.",
    "osMetaWin": "v0.12.2 unsignierter Installer (.exe & CLI .zip in Releases) · Mit Get-FileHash prüfen.",
    "osMetaLinux": "v0.12.2 AppImage (.deb & CLI .tar.gz in Releases) · SHA256SUMS.txt prüfen.",
    "caps": "Begrenzt Bytes pro Anfrage sowie Gesamtanfragen/-bytes pro X-Magpie-Task-Id.",
    "wiring": "Jede Anbindung sichert nach .magpie-rust.bak und .magpie-rust.json.",
    "starBannerBody": "Gib Magpie-Rust einen ⭐ Star auf GitHub — MIT, reines Rust, keine Telemetrie. Unabhängiges Projekt, nicht mit yetone/magpie verbunden.",
    "footer": "Unabhängiges Open-Source-Projekt; nicht mit yetone/magpie verbunden. Keine externen Fonts oder Tracker."
  },
  "fr": {
    "heroOverlineV2": "Ceinture de 6.7 MiB pour clés API · 17× plus léger · MIT",
    "heroTitle": "Fini les 429 à 2 h du matin et les factures en boucle.",
    "pageTitle": "Magpie-Rust · Ceinture 6.7 MiB pour agents à clés API",
    "heroTagline": "La ceinture de sécurité de 6.7 MiB pour agents à clés API.",
    "headline": "2 h du matin : Claude Code bloque sur un 429 — ou un agent en boucle brûle votre facture toute la nuit. Conçu pour les clés API, forfaits coding par clé (GLM, Kimi, DeepSeek) et modèles locaux, plus le passthrough d’abonnement pour un même agent (sans partage OAuth inter-agents) : bascule auto 429 et inter-protocoles, zéro double facturation 5xx, budgets anti-boucle, coupe-circuit mobile et restauration .magpie-rust.bak.",
    "micro1": "Clés API, forfaits coding & modèles locaux",
    "micro3": "Restauration .magpie-rust.bak à l’octet près",
    "bandKicker": "MAGPIE vs MAGPIE-RUST — COMPARAISON HONNÊTE",
    "bandSource": "v0.12.2 · mock local v0.5.0 · yetone/magpie v0.1.7254 ↗",
    "u4": "Restauration exacte .magpie-rust.bak",
    "whyTitle": "Comparaison honnête",
    "whyLead": "Utilisez yetone/magpie pour vous connecter avec des abonnements ChatGPT Pro / Claude Max. Utilisez Magpie-Rust pour vos clés API, forfaits coding (GLM, Kimi, DeepSeek) et modèles locaux comme ceinture de 6.7 MiB contre les 429 et boucles.",
    "cmpSub": "Connexion par abonnement (ChatGPT Pro / Claude Max)",
    "cmpSubOurs": "Passthrough d’abonnement (le même agent garde son abonnement + ceinture + bascule 429 vers clé API ; pas de partage OAuth par CGU)",
    "cmpSubMagpie": "Partage d’abonnement inter-agents",
    "cmpCli": "Commandes CLI style Magpie",
    "cmpWho": "Pour qui (Who it’s for)",
    "cmpWhoOurs": "Utilisateurs de clés API, forfaits coding et modèles locaux cherchant une ceinture contre les 429 et boucles coûteuses",
    "cmpWhoMagpie": "Utilisateurs mutualisant des abonnements ChatGPT Pro / Claude Max / Copilot",
    "cmpWhoDirect": "Clé unique, usage manuel léger",
    "b2Tag": "COMMANDES STYLE MAGPIE",
    "b2Title": "CLI familière, zéro lourdeur.",
    "b3Title": "Restauration .magpie-rust.bak exacte.",
    "b3Desc": "Sauvegarde fidèle avant modification et restauration bit à bit à la déconnexion.",
    "b4Desc": "Doublons et dépassements X-Magpie-Task-Id stoppés localement en HTTP 400 ; bouton PAUSE LAN HTTPS pour bloquer en HTTP 503.",
    "artifacts": "Le DMG macOS est signé en ad-hoc (codesign --verify --deep --strict réussit), non notarisé par Apple. Utilisez install.sh --desktop ou, sur macOS 15+, autorisez-le dans Réglages Système → Confidentialité et sécurité → Ouvrir quand même.",
    "installer": "Installez via Homebrew (brew install wnzai/tap/magpie-rust) ou le script (vérifie v0.12.2 .sha256 dans ~/.local/bin).",
    "desktopStartSub": "Téléchargez Magpie-Rust Desktop v0.12.2 ou utilisez Homebrew / CLI, puis vérifiez localement.",
    "osMetaMac": "v0.12.2 DMG signé ad-hoc · Utilisez install.sh --desktop ou macOS 15+ Réglages Système → Confidentialité et sécurité → Ouvrir quand même.",
    "osMetaWin": "v0.12.2 installeur non signé (.exe et CLI .zip dans Releases) · Vérifiez avec Get-FileHash.",
    "osMetaLinux": "v0.12.2 AppImage (.deb et CLI .tar.gz dans Releases) · Vérifiez SHA256SUMS.txt.",
    "caps": "Limite la taille par requête et les totaux par X-Magpie-Task-Id.",
    "wiring": "Sauvegarde chaque configuration dans .magpie-rust.bak et .magpie-rust.json.",
    "starBannerBody": "Ajoutez une ⭐ Star sur GitHub — licence MIT, Rust pur, zéro télémétrie. Projet indépendant, non affilié à yetone/magpie.",
    "footer": "Projet open-source indépendant, non affilié à yetone/magpie. Aucune police externe ni traceur."
  }
};
for (const [lang, extra] of Object.entries(v072Strings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
const v091Strings = {
  "en": {
    "navPrivacySharing": "Privacy & Sharing",
    "cmpShare": "LAN sharing + per-caller quotas",
    "cmpPace": "pace routing",
    "psTitle": "Privacy & Sharing",
    "psLead": "Keep secrets strictly in RAM, share one gateway across your LAN with per-caller quotas, and drain expiring accounts first with pace routing.",
    "ps1Tag": "IN-MEMORY REDACTION",
    "ps1Title": "Mask secrets before they leave your machine.",
    "ps1Desc": "Opt in with magpie-rust privacy on. API keys, private keys, tokens, emails, and checksum-valid card or ID numbers map to deterministic {{API_KEY_xxxx}} placeholders so prompt caches stay warm, then restore cleanly across JSON, SSE, and cross-protocol tool calls. Originals stay in RAM only.",
    "ps2Tag": "LAN SHARING + CALLER QUOTAS",
    "ps2Title": "Share on your LAN without handing out provider keys.",
    "ps2Desc": "Off by default (127.0.0.1 only). Run share on and issue SHA-256 hashed caller keys with constant-time verification and per-caller daily token, monthly USD, and model caps. Missing or bad keys get HTTP 401; exhausted caps get HTTP 429 with reset time. /api/status checks caller keys on LAN too, while the phone breaker keeps its separate LAN HTTPS pairing."
  },
  "zh-CN": {
    "navPrivacySharing": "隐私与共享",
    "cmpShare": "局域网共享 + 每调用方限额",
    "cmpPace": "pace 路由",
    "psTitle": "隐私脱敏与局域网共享",
    "psLead": "原文仅留内存不落盘，支持带独立限额的局域网共享，并用 pace 路由优先消化即将重置的额度。",
    "ps1Tag": "内存级隐私脱敏",
    "ps1Title": "敏感信息出机前自动替换，回复里无损还原。",
    "ps1Desc": "执行 magpie-rust privacy on 即可开启。API Key、私钥、token、邮箱及通过校验的卡号/证件号替换为稳定占位符（{{API_KEY_xxxx}}），不破坏 prompt 缓存；在 JSON、SSE 和跨协议工具调用回复里自动换回原值，原文只存内存、绝不落盘。",
    "ps2Tag": "局域网共享 + 调用方限额",
    "ps2Title": "局域网共享网关，不再分发上游原始 Key。",
    "ps2Desc": "默认关闭（仅监听 127.0.0.1）。运行 share on 并签发仅落盘 SHA-256 哈希的调用方 Key（常数时间比对、绝不写日志），可限制日 token、月费用与模型白名单。无 Key/错 Key 返回 401，超限返回 429 与重置时间；局域网访问 /api/status 同样校验 Key，手机急停沿用独立 LAN HTTPS 配对。"
  },
  "zh-TW": {
    "navPrivacySharing": "隱私與共享",
    "cmpShare": "區域網路共享 + 每呼叫方限額",
    "cmpPace": "pace 路由",
    "psTitle": "隱私脫敏與區域網路共享",
    "psLead": "原文僅存記憶體不落盤，支援獨立限額的區域網路共享，並用 pace 路由優先消化即將重置的額度。",
    "ps1Tag": "記憶體級隱私脫敏",
    "ps1Title": "敏感資訊離機前自動替換，回覆中無損還原。",
    "ps1Desc": "執行 magpie-rust privacy on 開啟。API Key、私鑰、token、信箱與通過校驗的卡號/證件號替換為穩定佔位符（{{API_KEY_xxxx}}），維持 prompt 快取命中；JSON、SSE 與跨協定工具呼叫自動還原，原文只存記憶體。",
    "ps2Tag": "區域網路共享 + 呼叫方限額",
    "ps2Title": "區網共享閘道，無需交出原始上游 Key。",
    "ps2Desc": "預設關閉（僅監聽 127.0.0.1）。執行 share on 並簽發僅存 SHA-256 雜湊的呼叫方 Key（常數時間比對、不進日誌），支援日 token、月費用與模型上限。無 Key 回傳 401、超限回傳 429 與重置時間；區網存取 /api/status 同樣驗證 Key，手機急停沿用獨立 LAN HTTPS 配對。"
  },
  "ja": {
    "navPrivacySharing": "プライバシーと共有",
    "cmpShare": "LAN 共有 + 呼び出し元別上限",
    "cmpPace": "pace ルーティング",
    "psTitle": "プライバシー保護と LAN 共有",
    "psLead": "機密情報はメモリ内のみで置換・復元し、呼び出し元別の上限付きで LAN 共有、pace ルーティングでリセット間近の枠を優先消化します。",
    "ps1Tag": "メモリ内マスキング",
    "ps1Title": "送信前に機密情報を置換、応答で正確に復元。",
    "ps1Desc": "magpie-rust privacy on で有効化。API キー・秘密鍵・トークン・メール・チェックサム通過のカード番号等を決定的な {{API_KEY_xxxx}} へ置換しプロンプトキャッシュを維持。JSON・SSE・異プロトコルのツール呼び出しでも自動復元し、原文はディスクへ一切書き出しません。",
    "ps2Tag": "LAN 共有 + 呼び出し元上限",
    "ps2Title": "プロバイダーの生キーを渡さず LAN 共有。",
    "ps2Desc": "既定はオフ（127.0.0.1 のみ）。share on と SHA-256 ハッシュ保存の呼び出し元キー（定数時間検証・ログ非記録）で日次トークン・月次 USD・モデル上限を設定。不正キーは 401、上限超過はリセット時刻付き 429。LAN 上の /api/status もキー検証し、スマホ緊急停止は独立した LAN HTTPS ペアリングを維持します。"
  },
  "ko": {
    "navPrivacySharing": "프라이버시 및 공유",
    "cmpShare": "LAN 공유 + 호출자별 한도",
    "cmpPace": "pace 라우팅",
    "psTitle": "프라이버시 보호 & LAN 공유",
    "psLead": "민감 정보는 메모리에만 보관하고, 호출자별 한도로 LAN에서 안전하게 공유하며, pace 라우팅으로 리셋이 임박한 한도를 먼저 소진합니다.",
    "ps1Tag": "메모리 내 마스킹",
    "ps1Title": "외부 전송 전 비밀 값을 치환하고 응답에서 복원.",
    "ps1Desc": "magpie-rust privacy on으로 활성화합니다. API 키, 개인 키, 토큰, 이메일, 체크섬 검증 카드/신분번호를 결정적 {{API_KEY_xxxx}} 자리표시자로 바꿔 프롬프트 캐시를 유지하며 JSON·SSE·교차 프로토콜 도구 호출에서 자동 복원합니다. 원문은 RAM에만 남습니다.",
    "ps2Tag": "LAN 공유 + 호출자 한도",
    "ps2Title": "원본 공급자 키를 노출하지 않고 LAN 공유.",
    "ps2Desc": "기본값은 꺼짐(127.0.0.1 전용). share on으로 열고 SHA-256 해시만 저장하는 호출자 키(상수 시간 비교, 로그 미기록)에 일간 토큰·월간 USD·모델 한도를 부여합니다. 잘못된 키는 401, 한도 초과는 리셋 시각과 함께 429를 반환합니다. LAN의 /api/status도 키를 검사하며 휴대폰 차단기는 별도 LAN HTTPS 페어링을 유지합니다."
  },
  "es": {
    "navPrivacySharing": "Privacidad y LAN",
    "cmpShare": "Compartición LAN + cuotas por llamador",
    "cmpPace": "Enrutamiento pace",
    "psTitle": "Privacidad y compartición LAN",
    "psLead": "Mantén los secretos solo en RAM, comparte una pasarela en tu LAN con cuotas por llamador y consume antes las cuentas próximas a reiniciarse con pace.",
    "ps1Tag": "ANONIMIZACIÓN EN MEMORIA",
    "ps1Title": "Enmascara secretos antes de salir de tu equipo.",
    "ps1Desc": "Actívalo con magpie-rust privacy on. Claves API, claves privadas, tokens, correos y tarjetas/IDs válidos pasan a marcadores deterministas {{API_KEY_xxxx}} que preservan la caché de prompts y se restauran en JSON, SSE y llamadas a herramientas. Solo en RAM.",
    "ps2Tag": "COMPARTICIÓN LAN + CUOTAS",
    "ps2Title": "Comparte en tu LAN sin entregar las claves reales.",
    "ps2Desc": "Desactivado por defecto (solo 127.0.0.1). Ejecuta share on y crea claves con hash SHA-256 (comparación en tiempo constante, nunca registradas) con límites diarios de tokens, USD mensuales y modelos. Sin clave devuelve 401; al superar cuota, 429 con hora de reinicio. /api/status también exige clave en LAN; el corte móvil conserva su emparejamiento HTTPS LAN."
  },
  "de": {
    "navPrivacySharing": "Datenschutz & LAN",
    "cmpShare": "LAN-Freigabe + Quotas pro Aufrufer",
    "cmpPace": "pace-Routing",
    "psTitle": "Datenschutz & LAN-Freigabe",
    "psLead": "Geheimnisse bleiben strikt im RAM, ein Gateway lässt sich mit Aufrufer-Limits im LAN teilen und pace nutzt bald zurückgesetzte Kontingente zuerst.",
    "ps1Tag": "IN-MEMORY-SCHWÄRZUNG",
    "ps1Title": "Sensible Daten maskieren, bevor sie den Rechner verlassen.",
    "ps1Desc": "Aktivierung per magpie-rust privacy on. API-Keys, Private Keys, Tokens, E-Mails sowie prüfsummengültige Karten-/Ausweisnummern werden stabil als {{API_KEY_xxxx}} maskiert (Prompt-Cache bleibt erhalten) und in JSON, SSE sowie Tool-Calls wiederhergestellt — rein im RAM.",
    "ps2Tag": "LAN-FREIGABE + AUFRUFER-QUOTAS",
    "ps2Title": "Im LAN teilen, ohne Provider-Keys herauszugeben.",
    "ps2Desc": "Standardmäßig aus (nur 127.0.0.1). Mit share on und SHA-256-gehashten Aufrufer-Keys (Konstantzeit-Prüfung, nie geloggt) gelten Tages-Token-, Monats-USD- und Modell-Limits. Fehlende Keys erhalten 401, überschrittene Quotas 429 samt Reset-Zeit. Auch /api/status prüft Keys im LAN; das Handy-Not-Aus nutzt weiter sein LAN-HTTPS-Pairing."
  },
  "fr": {
    "navPrivacySharing": "Confidentialité & LAN",
    "cmpShare": "Partage LAN + quotas par appelant",
    "cmpPace": "Routage pace",
    "psTitle": "Confidentialité & Partage LAN",
    "psLead": "Gardez les secrets strictement en RAM, partagez une passerelle sur votre LAN avec quotas par appelant et consommez d’abord les quotas proches du reset avec pace.",
    "ps1Tag": "ANONYMISATION EN MÉMOIRE",
    "ps1Title": "Masquez les secrets avant qu’ils ne quittent votre machine.",
    "ps1Desc": "Activez via magpie-rust privacy on. Clés API, clés privées, jetons, e-mails et numéros valides sont remplacés par des jetons stables {{API_KEY_xxxx}} (cache de prompt préservé), puis restaurés en JSON, SSE et appels d’outils — uniquement en RAM.",
    "ps2Tag": "PARTAGE LAN + QUOTAS",
    "ps2Title": "Partagez sur votre LAN sans exposer vos clés fournisseurs.",
    "ps2Desc": "Désactivé par défaut (127.0.0.1 seul). Activez share on et émettez des clés hachées SHA-256 (comparaison en temps constant, jamais journalisées) avec plafonds quotidiens, mensuels et par modèle. Clé absente → 401 ; quota atteint → 429 avec heure de reset. /api/status vérifie aussi la clé sur le LAN ; le coupe-circuit mobile garde son appairage HTTPS LAN."
  }
};
for (const [lang, extra] of Object.entries(v091Strings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
const cmpTableStrings = {
  "en": {
    "cmpBinOurs": "**6.7 MiB** single Rust binary (17× smaller)",
    "cmpBinMagpie": "111.1 MiB Go binary (v0.1.7254)",
    "cmpDmgOurs": "**6.1 MiB** Tauri 2 DMG (7.4× smaller)",
    "cmpRamOurs": "**4.6 MiB** idle · 5.6 MiB post-load",
    "cmpRamMagpie": "Go runtime + GUI shell",
    "cmpLatMagpie": "Local Go proxy hop",
    "cmpCliMagpie": "Native",
    "cmpCliDirect": "Hand-edit configs",
    "cmp429Ours": "Auto-hop + OpenAI ↔ Anthropic fail-closed bridge",
    "cmpBuiltin": "Built-in",
    "cmp429Direct": "Agent stops on 429",
    "cmp5xxOurs": "Default-safe (opt-in `Idempotency-Key` / `--failover-on-5xx`)",
    "cmp5xxMagpie": "Standard retry",
    "cmp5xxDirect": "Client-dependent",
    "cmpLoopOurs": "Local `HTTP 400` + duplicate window block (`X-Magpie-Task-Id`)",
    "cmpNotBuiltin": "Not built-in",
    "cmpLoopDirect": "Silent bill burn",
    "cmpPhoneOurs": "LAN HTTPS PWA + ~80 KiB signed APK → `HTTP 503`",
    "cmpPhoneDirect": "No remote cutoff",
    "cmpRestoreOurs": "Lossless `.magpie-rust.bak` (auto-migrates legacy backups)",
    "cmpRestoreMagpie": "Config rewrite",
    "cmpRestoreDirect": "Manual backup",
    "cmpPrivacyOurs": "`magpie-rust privacy on` (stable placeholders, JSON/SSE/bridge, RAM-only)",
    "cmpPrivacyDirect": "Raw secrets sent",
    "cmpCostOurs": "Built-in pricing table + `price set`, `quota` USD cost",
    "cmpCostDirect": "Check dashboards",
    "cmpManualSwitch": "Manual switching",
    "cmpShareOurs": "`share on` + `key add` (SHA-256 keys, daily/monthly caps → `429`, `/api/status` gated)",
    "cmpShareDirect": "Share raw keys",
    "cmpPaceOurs": "`routing=pace` (`remaining_quota / time_to_reset` via `--quota-limit` & `--quota-reset`)"
  },
  "zh-CN": {
    "cmpWho": "适用人群",
    "cmpBinOurs": "**6.7 MiB** 纯 Rust 单二进制（体积小 17×）",
    "cmpBinMagpie": "111.1 MiB Go 二进制（v0.1.7254）",
    "cmpDmgOurs": "**6.1 MiB** Tauri 2 DMG（体积小 7.4×）",
    "cmpRamOurs": "空闲 **4.6 MiB** · 压测后 5.6 MiB",
    "cmpRamMagpie": "Go 运行时 + GUI 壳",
    "cmpLatMagpie": "本地 Go 代理转发",
    "cmpCliMagpie": "原生",
    "cmpCliDirect": "手动改配置",
    "cmp429Ours": "自动换号 + OpenAI ↔ Anthropic 失败即停桥接",
    "cmpBuiltin": "内置",
    "cmp429Direct": "撞 429 直接卡死",
    "cmp5xxOurs": "默认不重发（按需开启 `Idempotency-Key` / `--failover-on-5xx`）",
    "cmp5xxMagpie": "常规重试",
    "cmp5xxDirect": "取决于客户端",
    "cmpLoopOurs": "本地 `HTTP 400` 拦截 + 重复窗口去重（`X-Magpie-Task-Id`）",
    "cmpNotBuiltin": "未内置",
    "cmpLoopDirect": "静默烧账单",
    "cmpPhoneOurs": "局域网 HTTPS PWA + ~80 KiB 签名 APK → `HTTP 503`",
    "cmpPhoneDirect": "无远程急停",
    "cmpRestoreOurs": "无损 `.magpie-rust.bak`（自动迁移旧版备份）",
    "cmpRestoreMagpie": "重写配置",
    "cmpRestoreDirect": "手动备份",
    "cmpPrivacyOurs": "`magpie-rust privacy on`（稳定占位符，覆盖 JSON/SSE/桥接，仅存内存）",
    "cmpPrivacyDirect": "明文发往上游",
    "cmpCostOurs": "内置价格表 + `price set`，`quota` 实时算 USD 费用",
    "cmpCostDirect": "逐个查控制台",
    "cmpManualSwitch": "手动切换",
    "cmpShareOurs": "`share on` + `key add`（SHA-256 密钥，日/月限额 → `429`，`/api/status` 鉴权）",
    "cmpShareDirect": "直接共享原始 Key",
    "cmpPaceOurs": "`routing=pace`（按 `--quota-limit` 与 `--quota-reset` 计算 `remaining_quota / time_to_reset`）"
  },
  "zh-TW": {
    "cmpWho": "適用族群",
    "cmpBinOurs": "**6.7 MiB** 純 Rust 單一執行檔（體積小 17×）",
    "cmpBinMagpie": "111.1 MiB Go 執行檔（v0.1.7254）",
    "cmpDmgOurs": "**6.1 MiB** Tauri 2 DMG（體積小 7.4×）",
    "cmpRamOurs": "空閒 **4.6 MiB** · 壓測後 5.6 MiB",
    "cmpRamMagpie": "Go 執行期 + GUI 外殼",
    "cmpLatMagpie": "本機 Go 代理轉發",
    "cmpCliMagpie": "原生",
    "cmpCliDirect": "手動改設定",
    "cmp429Ours": "自動換號 + OpenAI ↔ Anthropic 失敗即停橋接",
    "cmpBuiltin": "內建",
    "cmp429Direct": "遇 429 直接卡住",
    "cmp5xxOurs": "預設不重送（按需啟用 `Idempotency-Key` / `--failover-on-5xx`）",
    "cmp5xxMagpie": "常規重試",
    "cmp5xxDirect": "取決於用戶端",
    "cmpLoopOurs": "本機 `HTTP 400` 攔截 + 重複視窗去重（`X-Magpie-Task-Id`）",
    "cmpNotBuiltin": "未內建",
    "cmpLoopDirect": "靜默燒帳單",
    "cmpPhoneOurs": "區域網路 HTTPS PWA + ~80 KiB 簽名 APK → `HTTP 503`",
    "cmpPhoneDirect": "無遠端急停",
    "cmpRestoreOurs": "無損 `.magpie-rust.bak`（自動遷移舊版備份）",
    "cmpRestoreMagpie": "重寫設定",
    "cmpRestoreDirect": "手動備份",
    "cmpPrivacyOurs": "`magpie-rust privacy on`（穩定佔位符，涵蓋 JSON/SSE/橋接，僅存記憶體）",
    "cmpPrivacyDirect": "明文送往上游",
    "cmpCostOurs": "內建價目表 + `price set`，`quota` 顯示 USD 費用",
    "cmpCostDirect": "逐一查主控台",
    "cmpManualSwitch": "手動切換",
    "cmpShareOurs": "`share on` + `key add`（SHA-256 金鑰，日/月限額 → `429`，`/api/status` 驗證）",
    "cmpShareDirect": "直接共享原始 Key",
    "cmpPaceOurs": "`routing=pace`（依 `--quota-limit` 與 `--quota-reset` 計算 `remaining_quota / time_to_reset`）"
  },
  "ja": {
    "cmpWho": "向いている人",
    "cmpBinOurs": "**6.7 MiB** 単一 Rust バイナリ（17× 軽量）",
    "cmpBinMagpie": "111.1 MiB Go バイナリ（v0.1.7254）",
    "cmpDmgOurs": "**6.1 MiB** Tauri 2 DMG（7.4× 軽量）",
    "cmpRamOurs": "アイドル **4.6 MiB** · 負荷後 5.6 MiB",
    "cmpRamMagpie": "Go ランタイム + GUI シェル",
    "cmpLatMagpie": "ローカル Go プロキシ経由",
    "cmpCliMagpie": "ネイティブ",
    "cmpCliDirect": "設定を手動編集",
    "cmp429Ours": "自動切替 + OpenAI ↔ Anthropic 安全停止ブリッジ",
    "cmpBuiltin": "内蔵",
    "cmp429Direct": "429 でエージェント停止",
    "cmp5xxOurs": "既定で再送なし（`Idempotency-Key` / `--failover-on-5xx` で有効化）",
    "cmp5xxMagpie": "通常リトライ",
    "cmp5xxDirect": "クライアント依存",
    "cmpLoopOurs": "ローカル `HTTP 400` + 重複ウィンドウ遮断（`X-Magpie-Task-Id`）",
    "cmpNotBuiltin": "未搭載",
    "cmpLoopDirect": "気づかぬまま課金増加",
    "cmpPhoneOurs": "LAN HTTPS PWA + ~80 KiB 署名済み APK → `HTTP 503`",
    "cmpPhoneDirect": "遠隔停止なし",
    "cmpRestoreOurs": "可逆 `.magpie-rust.bak`（旧バックアップを自動移行）",
    "cmpRestoreMagpie": "設定を上書き",
    "cmpRestoreDirect": "手動バックアップ",
    "cmpPrivacyOurs": "`magpie-rust privacy on`（固定プレースホルダ・JSON/SSE/変換対応・RAM のみ）",
    "cmpPrivacyDirect": "秘匿情報をそのまま送信",
    "cmpCostOurs": "価格表内蔵 + `price set`、`quota` で USD 費用表示",
    "cmpCostDirect": "各管理画面で確認",
    "cmpManualSwitch": "手動切替",
    "cmpShareOurs": "`share on` + `key add`（SHA-256 キー、日/月上限 → `429`、`/api/status` 認証）",
    "cmpShareDirect": "元キーを直接共有",
    "cmpPaceOurs": "`routing=pace`（`--quota-limit` と `--quota-reset` で `remaining_quota / time_to_reset` を算出）"
  },
  "ko": {
    "cmpWho": "추천 대상",
    "cmpBinOurs": "**6.7 MiB** 단일 Rust 바이너리 (17× 작음)",
    "cmpBinMagpie": "111.1 MiB Go 바이너리 (v0.1.7254)",
    "cmpDmgOurs": "**6.1 MiB** Tauri 2 DMG (7.4× 작음)",
    "cmpRamOurs": "유휴 **4.6 MiB** · 부하 후 5.6 MiB",
    "cmpRamMagpie": "Go 런타임 + GUI 셸",
    "cmpLatMagpie": "로컬 Go 프록시 경유",
    "cmpCliMagpie": "기본 지원",
    "cmpCliDirect": "설정 파일 수동 편집",
    "cmp429Ours": "자동 전환 + OpenAI ↔ Anthropic 안전 차단 브리지",
    "cmpBuiltin": "내장",
    "cmp429Direct": "429 발생 시 중단",
    "cmp5xxOurs": "기본 안전(재전송 안 함, `Idempotency-Key` / `--failover-on-5xx` 선택)",
    "cmp5xxMagpie": "일반 재시도",
    "cmp5xxDirect": "클라이언트 의존",
    "cmpLoopOurs": "로컬 `HTTP 400` + 중복 구간 차단 (`X-Magpie-Task-Id`)",
    "cmpNotBuiltin": "미내장",
    "cmpLoopDirect": "무음 요금 폭주",
    "cmpPhoneOurs": "LAN HTTPS PWA + ~80 KiB 서명 APK → `HTTP 503`",
    "cmpPhoneDirect": "원격 차단 없음",
    "cmpRestoreOurs": "무손실 `.magpie-rust.bak` (기존 백업 자동 이전)",
    "cmpRestoreMagpie": "설정 덮어쓰기",
    "cmpRestoreDirect": "수동 백업",
    "cmpPrivacyOurs": "`magpie-rust privacy on` (일관된 치환자, JSON/SSE/브리지, RAM 전용)",
    "cmpPrivacyDirect": "원본 비밀 그대로 전송",
    "cmpCostOurs": "내장 요금표 + `price set`, `quota` USD 비용 표시",
    "cmpCostDirect": "대시보드 직접 확인",
    "cmpManualSwitch": "수동 전환",
    "cmpShareOurs": "`share on` + `key add` (SHA-256 키, 일/월 한도 → `429`, `/api/status` 인증)",
    "cmpShareDirect": "원본 키 직접 공유",
    "cmpPaceOurs": "`routing=pace` (`--quota-limit` 및 `--quota-reset` 기반 `remaining_quota / time_to_reset`)"
  },
  "es": {
    "cmpWho": "Para quién es",
    "cmpBinOurs": "**6.7 MiB** binario único Rust (17× más ligero)",
    "cmpBinMagpie": "111.1 MiB binario Go (v0.1.7254)",
    "cmpDmgOurs": "**6.1 MiB** DMG Tauri 2 (7.4× más ligero)",
    "cmpRamOurs": "**4.6 MiB** en reposo · 5.6 MiB tras carga",
    "cmpRamMagpie": "Entorno Go + interfaz GUI",
    "cmpLatMagpie": "Salto de proxy Go local",
    "cmpCliMagpie": "Nativo",
    "cmpCliDirect": "Editar archivos a mano",
    "cmp429Ours": "Salto automático + puente estricto OpenAI ↔ Anthropic",
    "cmpBuiltin": "Integrado",
    "cmp429Direct": "El agente se detiene en 429",
    "cmp5xxOurs": "Seguro por defecto (`Idempotency-Key` / `--failover-on-5xx` opcional)",
    "cmp5xxMagpie": "Reintento estándar",
    "cmp5xxDirect": "Depende del cliente",
    "cmpLoopOurs": "`HTTP 400` local + bloqueo por duplicados (`X-Magpie-Task-Id`)",
    "cmpNotBuiltin": "No integrado",
    "cmpLoopDirect": "Gasto silencioso",
    "cmpPhoneOurs": "PWA LAN HTTPS + APK firmado de ~80 KiB → `HTTP 503`",
    "cmpPhoneDirect": "Sin corte remoto",
    "cmpRestoreOurs": "`.magpie-rust.bak` sin pérdida (migra copias antiguas)",
    "cmpRestoreMagpie": "Reescritura de configuración",
    "cmpRestoreDirect": "Respaldo manual",
    "cmpPrivacyOurs": "`magpie-rust privacy on` (marcadores estables, JSON/SSE/puente, solo RAM)",
    "cmpPrivacyDirect": "Envía secretos en claro",
    "cmpCostOurs": "Tarifario integrado + `price set`, costo USD en `quota`",
    "cmpCostDirect": "Revisar paneles",
    "cmpManualSwitch": "Cambio manual",
    "cmpShareOurs": "`share on` + `key add` (claves SHA-256, topes diarios/mensuales → `429`, `/api/status` protegido)",
    "cmpShareDirect": "Compartir claves reales",
    "cmpPaceOurs": "`routing=pace` (`remaining_quota / time_to_reset` mediante `--quota-limit` y `--quota-reset`)"
  },
  "de": {
    "cmpWho": "Für wen gedacht",
    "cmpBinOurs": "**6.7 MiB** einzelnes Rust-Binary (17× kleiner)",
    "cmpBinMagpie": "111.1 MiB Go-Binary (v0.1.7254)",
    "cmpDmgOurs": "**6.1 MiB** Tauri-2-DMG (7.4× kleiner)",
    "cmpRamOurs": "**4.6 MiB** Leerlauf · 5.6 MiB nach Last",
    "cmpRamMagpie": "Go-Laufzeit + GUI-Hülle",
    "cmpLatMagpie": "Lokaler Go-Proxy",
    "cmpCliMagpie": "Nativ",
    "cmpCliDirect": "Manuell konfigurieren",
    "cmp429Ours": "Auto-Wechsel + OpenAI ↔ Anthropic-Brücke (Fail-Closed)",
    "cmpBuiltin": "Integriert",
    "cmp429Direct": "Agent stoppt bei 429",
    "cmp5xxOurs": "Standardmäßig sicher (optional `Idempotency-Key` / `--failover-on-5xx`)",
    "cmp5xxMagpie": "Standard-Wiederholung",
    "cmp5xxDirect": "Client-abhängig",
    "cmpLoopOurs": "Lokales `HTTP 400` + Duplikatsperre (`X-Magpie-Task-Id`)",
    "cmpNotBuiltin": "Nicht integriert",
    "cmpLoopDirect": "Unbemerkte Kosten",
    "cmpPhoneOurs": "LAN-HTTPS-PWA + ~80 KiB signiertes APK → `HTTP 503`",
    "cmpPhoneDirect": "Kein Fern-Not-Aus",
    "cmpRestoreOurs": "Verlustfreies `.magpie-rust.bak` (migriert alte Backups)",
    "cmpRestoreMagpie": "Konfiguration überschrieben",
    "cmpRestoreDirect": "Manuelle Sicherung",
    "cmpPrivacyOurs": "`magpie-rust privacy on` (stabile Platzhalter, JSON/SSE/Brücke, nur im RAM)",
    "cmpPrivacyDirect": "Klartext-Geheimnisse gesendet",
    "cmpCostOurs": "Integrierte Preistabelle + `price set`, USD-Kosten in `quota`",
    "cmpCostDirect": "Dashboards prüfen",
    "cmpManualSwitch": "Manueller Wechsel",
    "cmpShareOurs": "`share on` + `key add` (SHA-256-Keys, Tages-/Monatslimits → `429`, `/api/status` geschützt)",
    "cmpShareDirect": "Provider-Keys direkt teilen",
    "cmpPaceOurs": "`routing=pace` (`remaining_quota / time_to_reset` über `--quota-limit` & `--quota-reset`)"
  },
  "fr": {
    "cmpWho": "Pour qui",
    "cmpBinOurs": "**6.7 MiB** binaire Rust unique (17× plus léger)",
    "cmpBinMagpie": "111.1 MiB binaire Go (v0.1.7254)",
    "cmpDmgOurs": "**6.1 MiB** DMG Tauri 2 (7.4× plus léger)",
    "cmpRamOurs": "**4.6 MiB** au repos · 5.6 MiB après charge",
    "cmpRamMagpie": "Moteur Go + enveloppe GUI",
    "cmpLatMagpie": "Saut proxy Go local",
    "cmpCliMagpie": "Natif",
    "cmpCliDirect": "Édition manuelle des configs",
    "cmp429Ours": "Bascule auto + pont strict OpenAI ↔ Anthropic",
    "cmpBuiltin": "Intégré",
    "cmp429Direct": "Agent bloqué sur 429",
    "cmp5xxOurs": "Sûr par défaut (`Idempotency-Key` / `--failover-on-5xx` en option)",
    "cmp5xxMagpie": "Nouvelle tentative standard",
    "cmp5xxDirect": "Selon le client",
    "cmpLoopOurs": "`HTTP 400` local + blocage des doublons (`X-Magpie-Task-Id`)",
    "cmpNotBuiltin": "Non intégré",
    "cmpLoopDirect": "Facture qui dérape",
    "cmpPhoneOurs": "PWA LAN HTTPS + APK signé ~80 KiB → `HTTP 503`",
    "cmpPhoneDirect": "Aucun arrêt à distance",
    "cmpRestoreOurs": "`.magpie-rust.bak` sans perte (migre les anciennes sauvegardes)",
    "cmpRestoreMagpie": "Réécriture de la config",
    "cmpRestoreDirect": "Sauvegarde manuelle",
    "cmpPrivacyOurs": "`magpie-rust privacy on` (jetons stables, JSON/SSE/pont, RAM uniquement)",
    "cmpPrivacyDirect": "Secrets envoyés en clair",
    "cmpCostOurs": "Grille tarifaire intégrée + `price set`, coût USD dans `quota`",
    "cmpCostDirect": "Consulter les tableaux",
    "cmpManualSwitch": "Changement manuel",
    "cmpShareOurs": "`share on` + `key add` (clés SHA-256, plafonds jour/mois → `429`, `/api/status` protégé)",
    "cmpShareDirect": "Partage des clés brutes",
    "cmpPaceOurs": "`routing=pace` (`remaining_quota / time_to_reset` via `--quota-limit` et `--quota-reset`)"
  }
};
for (const [lang, extra] of Object.entries(cmpTableStrings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
const v011Strings = {
  "en": {
    "navOAuthHybrid": "OAuth & Hybrid",
    "heroOverlineV2": "6.7 MiB seatbelt for OAuth subscriptions & API keys · 17× smaller · MIT",
    "pageTitle": "Magpie-Rust · 6.7 MiB seatbelt for OAuth subscriptions & API-key agents",
    "heroTagline": "The 6.7 MiB seatbelt for OAuth subscriptions, API keys & local models.",
    "headline": "2 AM: Claude Code hits a 429 and freezes — or a looping agent burns through your API bill overnight. Import official Codex, Claude, or Gemini OAuth subscriptions in pure Rust and pair them with API-key fallbacks: subscription-first hybrid failover, proactive single-flight refresh, zero-PII status, zero 5xx double-billing, anti-loop budgets, and a phone kill-switch.",
    "micro1": "Official OAuth subscriptions + API-key hybrid failover",
    "whyLead": "New in v0.12.2: pure-Rust official OAuth subscription import (Codex, Claude, Gemini) with subscription-first → API-key hybrid failover, plus a 6.7 MiB seatbelt against 429 stalls and runaway bills.",
    "cmpSubOurs": "Pure-Rust OAuth import (`codex`/`claude`/`gemini` via `auth import|status|refresh`) + subscription-first → API-key hybrid failover + zero-PII `/api/status`",
    "cmpWhoOurs": "Developers combining official OAuth subscriptions, API keys, coding plans (GLM / Kimi / DeepSeek), & local models with a 6.7 MiB seatbelt",
    "v011Title": "OAuth subscriptions, hybrid failover & channel upgrades",
    "v011Lead": "New in v0.12.2: import official Codex, Claude, or Gemini subscription credentials in pure Rust, put subscriptions first with API-key fallback, and keep zero PII in logs or /api/status.",
    "v011OAuthTag": "OFFICIAL OAUTH SUBSCRIPTIONS · ZERO PII",
    "v011OAuthTitle": "Proactive expiry & single-flight 401 refresh — never leaks a token.",
    "v011OAuthDesc": "Import local credentials from Codex, Claude, Gemini, or original Magpie into 0600 magpie.json. Tokens, emails, and account IDs never appear in stdout, stderr, logs, --json, or /api/status. Near-expiry and 401 refreshes serialize behind a per-provider async lock and persist atomically.",
    "v011StateValid": "Valid",
    "v011MetaValid": "expires in 2h · Auto-refresh ready",
    "v011StateExpiring": "Expiring soon",
    "v011MetaExpiring": "Proactive single-flight refresh",
    "v011StateExpired": "Expired",
    "v011MetaExpired": "API fallback active · magpie-rust auth import gemini",
    "v011HybridTag": "HYBRID FAILOVER · SUB → API",
    "v011HybridTitle": "Drain subscription quota first, fall back to API keys on 429.",
    "v011HybridDesc": "Place OAuth subscription providers ahead of API-key providers in one routing group. On 429, quota exhaustion, or refresh failure, traffic seamlessly hops to your API key with accurate x-magpie-provider attribution and returns to the subscription on recovery.",
    "v011UpgradeTag": "CHANNEL-AWARE UPGRADES · NON-SILENT",
    "v011UpgradeTitle": "magpie-rust update detects your install channel and prints the exact command.",
    "v011UpgradeDesc": "Checks stable releases every 24 h with zero telemetry, never installs silently, and preserves your existing ~/.config/magpie-rust configuration.",
    "v011ChScript": "CLI Script",
    "v011ChDesktop": "Desktop macOS",
    "v011ChWin": "Windows ZIP",
    "v011UpgradeNote": "Run magpie-rust update anytime to inspect your detected channel; disable background checks with MAGPIE_RUST_NO_UPDATE_CHECK=1."
  },
  "zh-CN": {
    "navOAuthHybrid": "订阅与混用",
    "heroOverlineV2": "官方 OAuth 订阅与 API Key 的 6.7 MiB 安全带 · 体积小 17 倍 · MIT",
    "pageTitle": "Magpie-Rust · 官方 OAuth 订阅与 API Key 编程代理的 6.7 MiB 安全带",
    "heroTagline": "官方 OAuth 订阅、API Key 与本地模型的 6.7 MiB 安全带。",
    "headline": "凌晨 2 点 Claude Code 撞上 429 卡死，或者 Agent 死循环一夜烧干账单。v0.12.2 支持纯 Rust 导入 Codex / Claude / Gemini 官方 OAuth 订阅账号，并与 API Key 组成「订阅优先 + API 兜底」混合故障转移：临近过期主动刷新、单飞 401 锁刷新、零 PII 脱敏状态、5xx 防重复计费、防死循环预算与手机一键急停。",
    "micro1": "官方 OAuth 订阅 + API Key 混合故障转移",
    "whyLead": "v0.12.2 带来纯 Rust 官方 OAuth 订阅导入（Codex / Claude / Gemini）与「订阅优先 → API Key 兜底」混合故障转移，兼具 6.7 MiB 轻量安全带，防 429 断档与死循环烧账单。",
    "cmpSubOurs": "纯 Rust 官方 OAuth 导入（`auth import|status|refresh` 支持 `codex`/`claude`/`gemini`）+ 订阅优先 → API Key 混合故障转移 + 零 PII `/api/status`",
    "cmpWhoOurs": "同时使用官方 OAuth 订阅、API Key、coding plan（GLM / Kimi / DeepSeek）与本地模型，并需要 6.7 MiB 安全带的开发者",
    "v011Title": "官方 OAuth 订阅、混合故障转移与渠道感知升级",
    "v011Lead": "v0.12.2 新特性：纯 Rust 导入 Codex / Claude / Gemini 官方订阅凭据，按「订阅优先、API 兜底」平滑切换，且日志与 /api/status 严格零 PII 暴露。",
    "v011OAuthTag": "官方 OAUTH 订阅 · 零 PII 脱敏",
    "v011OAuthTitle": "过期主动刷新 + 401 单飞锁刷新，绝不泄露 Token 或邮箱。",
    "v011OAuthDesc": "支持从 Codex、Claude、Gemini 或原版 Magpie 导入凭据到 0600 权限的 magpie.json。stdout、stderr、日志、--json 与 /api/status 绝不输出 token、邮箱或 account_id；临近过期或 401 刷新经按 Provider 异步锁串行执行并原子落盘。",
    "v011StateValid": "有效",
    "v011MetaValid": "2 小时后过期 · 自动刷新就绪",
    "v011StateExpiring": "即将过期",
    "v011MetaExpiring": "临近过期主动单飞刷新",
    "v011StateExpired": "已过期",
    "v011MetaExpired": "已切 API 兜底 · magpie-rust auth import gemini",
    "v011HybridTag": "混合故障转移 · 订阅 → API",
    "v011HybridTitle": "先用官方订阅额度，撞 429 自动无缝切到 API Key。",
    "v011HybridDesc": "在同一路由组中将 OAuth 订阅排在 API Key 之前：遇 429、额度耗尽或刷新失败时自动切到 API Key 兜底，精准归因 x-magpie-provider 并分别记账，恢复后自动回到订阅账号。",
    "v011UpgradeTag": "渠道感知升级 · 绝不静默安装",
    "v011UpgradeTitle": "magpie-rust update 自动识别安装渠道，只打印对应升级命令。",
    "v011UpgradeDesc": "每 24 小时检查一次稳定版发布，零遥测、离线不阻塞、绝不静默覆盖，完整保留现有 ~/.config/magpie-rust 配置。",
    "v011ChScript": "安装脚本",
    "v011ChDesktop": "桌面端 macOS",
    "v011ChWin": "Windows ZIP",
    "v011UpgradeNote": "随时运行 magpie-rust update 查看当前识别的安装渠道；设置 MAGPIE_RUST_NO_UPDATE_CHECK=1 可关闭后台检查。"
  },
  "zh-TW": {
    "navOAuthHybrid": "訂閱與混用",
    "heroOverlineV2": "官方 OAuth 訂閱與 API Key 的 6.7 MiB 安全帶 · 體積小 17 倍 · MIT",
    "pageTitle": "Magpie-Rust · 官方 OAuth 訂閱與 API Key 程式代理的 6.7 MiB 安全帶",
    "heroTagline": "官方 OAuth 訂閱、API Key 與本機模型的 6.7 MiB 安全帶。",
    "headline": "凌晨 2 點 Claude Code 撞上 429 卡死，或 Agent 無限迴圈一夜燒光帳單。v0.12.2 支援純 Rust 匯入 Codex / Claude / Gemini 官方 OAuth 訂閱帳號，並與 API Key 組成「訂閱優先 + API 備援」混合容錯移轉：到期前主動更新、單飛 401 鎖更新、零 PII 狀態、5xx 防重複計費、防迴圈預算與手機一鍵急停。",
    "micro1": "官方 OAuth 訂閱 + API Key 混合容錯移轉",
    "whyLead": "v0.12.2 新增純 Rust 官方 OAuth 訂閱匯入（Codex / Claude / Gemini）與「訂閱優先 → API Key 備援」混合容錯移轉，兼具 6.7 MiB 輕量安全帶。",
    "cmpSubOurs": "純 Rust 官方 OAuth 匯入（`auth import|status|refresh` 支援 `codex`/`claude`/`gemini`）+ 訂閱優先 → API Key 混合容錯移轉 + 零 PII `/api/status`",
    "cmpWhoOurs": "同時使用官方 OAuth 訂閱、API Key、coding plan（GLM / Kimi / DeepSeek）與本機模型、需要 6.7 MiB 安全帶的開發者",
    "v011Title": "官方 OAuth 訂閱、混合容錯移轉與管道感知升級",
    "v011Lead": "v0.12.2 新功能：純 Rust 匯入 Codex / Claude / Gemini 官方訂閱憑證，以「訂閱優先、API 備援」平順切換，且日誌與 /api/status 嚴格零 PII 暴露。",
    "v011OAuthTag": "官方 OAUTH 訂閱 · 零 PII 脫敏",
    "v011OAuthTitle": "到期主動更新 + 401 單飛鎖更新，絕不外洩 Token 或信箱。",
    "v011OAuthDesc": "可從 Codex、Claude、Gemini 或原版 Magpie 匯入憑證至 0600 權限的 magpie.json。stdout、stderr、日誌、--json 與 /api/status 絕不顯示 token、信箱或 account_id；更新請求經非同步鎖串行執行並原子寫入。",
    "v011StateValid": "有效",
    "v011MetaValid": "2 小時後到期 · 自動更新就緒",
    "v011StateExpiring": "即將到期",
    "v011MetaExpiring": "臨近到期主動單飛更新",
    "v011StateExpired": "已過期",
    "v011MetaExpired": "API 備援生效中 · magpie-rust auth import gemini",
    "v011HybridTag": "混合容錯移轉 · 訂閱 → API",
    "v011HybridTitle": "先用官方訂閱額度，遇 429 無縫切換至 API Key。",
    "v011HybridDesc": "在同一個路由組將 OAuth 訂閱置於 API Key 之前：遇 429、額度耗盡或更新失敗時自動切換至 API Key 備援，精準標記 x-magpie-provider 並分帳統計，恢復後自動回到訂閱。",
    "v011UpgradeTag": "管道感知升級 · 絕不靜默安裝",
    "v011UpgradeTitle": "magpie-rust update 自動偵測安裝管道，提供對應升級指令。",
    "v011UpgradeDesc": "每 24 小時檢查穩定版釋出，零遙測、離線不阻塞、絕不靜默安裝，完整保留既有 ~/.config/magpie-rust 設定。",
    "v011ChScript": "安裝腳本",
    "v011ChDesktop": "桌面版 macOS",
    "v011ChWin": "Windows ZIP",
    "v011UpgradeNote": "隨時執行 magpie-rust update 查看偵測到的安裝管道；設定 MAGPIE_RUST_NO_UPDATE_CHECK=1 可停用背景檢查。"
  },
  "ja": {
    "navOAuthHybrid": "OAuth・ハイブリッド",
    "heroOverlineV2": "公式 OAuth サブスクと API キーのための 6.7 MiB 安全帯 · 17× 軽量 · MIT",
    "pageTitle": "Magpie-Rust · 公式 OAuth サブスクと API キー向け 6.7 MiB 安全帯",
    "heroTagline": "公式 OAuth サブスク・API キー・ローカルモデル向けの 6.7 MiB 安全帯。",
    "headline": "深夜 2 時の 429 停止もループ課金も防ぎます。v0.12.2 は純 Rust で Codex / Claude / Gemini 公式 OAuth サブスクを取り込み、サブスク優先＋API キー待機のハイブリッド切替を実現。期限前リフレッシュ、401 シングル・フライト更新、PII ゼロの /api/status、5xx 二重課金防止、スマホ緊急停止を備えます。",
    "micro1": "公式 OAuth サブスク + API キーのハイブリッド切替",
    "whyLead": "v0.12.2 で純 Rust の公式 OAuth サブスク取込（Codex / Claude / Gemini）とサブスク優先 → API キー待機のハイブリッド切替に対応。429 停止や暴走課金を防ぐ 6.7 MiB の安全帯です。",
    "cmpSubOurs": "純 Rust 公式 OAuth 取込（`auth import|status|refresh`：`codex`/`claude`/`gemini`）+ サブスク優先 → API キーハイブリッド切替 + PII ゼロ `/api/status`",
    "cmpWhoOurs": "公式 OAuth サブスク・API キー・コーディングプラン（GLM / Kimi / DeepSeek）・ローカルモデルを 6.7 MiB の安全帯で併用したい開発者",
    "v011Title": "公式 OAuth サブスク、ハイブリッド切替、チャネル対応アップグレード",
    "v011Lead": "v0.12.2 の新機能：Codex / Claude / Gemini の公式 OAuth 資格情報を純 Rust で取り込み、サブスク優先・API キー待機の切替と PII ゼロの状態表示を両立します。",
    "v011OAuthTag": "公式 OAUTH サブスク · PII ゼロ",
    "v011OAuthTitle": "期限前リフレッシュと 401 シングル・フライト更新 — トークンは一切出力しない。",
    "v011OAuthDesc": "Codex・Claude・Gemini・旧 Magpie から 0600 権限の magpie.json へ取り込み可能。トークン、メール、account_id はログや --json、/api/status に決して出力されません。更新はプロバイダー別ロックで直列化し原子的に保存されます。",
    "v011StateValid": "有効",
    "v011MetaValid": "残り 2 時間 · 自動更新に対応",
    "v011StateExpiring": "まもなく期限切れ",
    "v011MetaExpiring": "期限前シングル・フライト更新",
    "v011StateExpired": "期限切れ",
    "v011MetaExpired": "API 待機へ切替中 · magpie-rust auth import gemini",
    "v011HybridTag": "ハイブリッド切替 · サブスク → API",
    "v011HybridTitle": "まずサブスク枠を使い、429 時は自動で API キーへ退避。",
    "v011HybridDesc": "OAuth サブスクを API キーより先に配置したグループで、429・枠超過・更新失敗時に API キーへシームレス切替。x-magpie-provider 帰属と台帳を正確に分離し、回復後はサブスクへ戻ります。",
    "v011UpgradeTag": "チャネル対応アップグレード · 非サイレント",
    "v011UpgradeTitle": "magpie-rust update が導入チャネルを判定し正確なコマンドを提示。",
    "v011UpgradeDesc": "24 時間ごとに安定版のみ確認。テレメトリなし、サイレント導入なし、既存の ~/.config/magpie-rust 設定をそのまま保持します。",
    "v011ChScript": "CLI スクリプト",
    "v011ChDesktop": "Desktop macOS",
    "v011ChWin": "Windows ZIP",
    "v011UpgradeNote": "magpie-rust update で検出チャネルをいつでも確認できます。MAGPIE_RUST_NO_UPDATE_CHECK=1 で自動確認を無効化できます。"
  },
  "ko": {
    "navOAuthHybrid": "OAuth·하이브리드",
    "heroOverlineV2": "공식 OAuth 구독 및 API 키를 위한 6.7 MiB 안전벨트 · 17× 작음 · MIT",
    "pageTitle": "Magpie-Rust · 공식 OAuth 구독과 API 키 에이전트용 6.7 MiB 안전벨트",
    "heroTagline": "공식 OAuth 구독, API 키, 로컬 모델을 위한 6.7 MiB 안전벨트.",
    "headline": "새벽 2시 429 중단과 루프 과금 폭주를 막습니다. v0.12.2은 순수 Rust로 Codex / Claude / Gemini 공식 OAuth 구독을 가져오고 구독 우선 + API 키 폴백 하이브리드 장애 조치를 지원합니다. 만료 전 자동 갱신, 401 단일 비행 락, PII 비노출 /api/status, 5xx 이중 과금 방지, 휴대폰 차단기를 제공합니다.",
    "micro1": "공식 OAuth 구독 + API 키 하이브리드 장애 조치",
    "whyLead": "v0.12.2은 순수 Rust 공식 OAuth 구독 가져오기(Codex / Claude / Gemini)와 구독 우선 → API 키 폴백 하이브리드 장애 조치를 6.7 MiB 안전벨트에 담았습니다.",
    "cmpSubOurs": "순수 Rust 공식 OAuth 가져오기(`auth import|status|refresh`: `codex`/`claude`/`gemini`) + 구독 우선 → API 키 하이브리드 폴백 + PII 비노출 `/api/status`",
    "cmpWhoOurs": "공식 OAuth 구독, API 키, 코딩 플랜(GLM / Kimi / DeepSeek), 로컬 모델을 6.7 MiB 안전벨트와 함께 쓰는 개발자",
    "v011Title": "공식 OAuth 구독, 하이브리드 장애 조치, 채널 인식 업그레이드",
    "v011Lead": "v0.12.2 신규: Codex / Claude / Gemini 공식 구독 자격 증명을 순수 Rust로 가져와 구독 우선 + API 키 폴백으로 전환하며 로그와 /api/status에 PII를 전혀 남기지 않습니다.",
    "v011OAuthTag": "공식 OAUTH 구독 · PII 비노출",
    "v011OAuthTitle": "만료 전 선제 갱신 & 401 단일 비행 갱신 — 토큰을 절대 노출하지 않습니다.",
    "v011OAuthDesc": "Codex, Claude, Gemini 또는 기존 Magpie 자격 증명을 0600 magpie.json으로 가져옵니다. 토큰, 이메일, account_id는 로그, --json, /api/status에 절대 출력되지 않으며 갱신은 공급자별 비동기 락으로 원자적 저장됩니다.",
    "v011StateValid": "유효",
    "v011MetaValid": "2시간 후 만료 · 자동 갱신 준비됨",
    "v011StateExpiring": "곧 만료",
    "v011MetaExpiring": "만료 전 단일 비행 갱신",
    "v011StateExpired": "만료됨",
    "v011MetaExpired": "API 폴백 활성 · magpie-rust auth import gemini",
    "v011HybridTag": "하이브리드 장애 조치 · 구독 → API",
    "v011HybridTitle": "구독 한도를 먼저 쓰고, 429 시 API 키로 자동 폴백.",
    "v011HybridDesc": "라우팅 그룹에서 OAuth 구독을 API 키 앞에 배치하세요. 429·한도 초과·갱신 실패 시 x-magpie-provider 귀속과 사용량 분리 기록을 유지하며 API 키로 전환하고 복구 시 구독으로 돌아옵니다.",
    "v011UpgradeTag": "채널 인식 업그레이드 · 비자동 설치",
    "v011UpgradeTitle": "magpie-rust update가 설치 채널을 감지해 정확한 명령을 안내합니다.",
    "v011UpgradeDesc": "24시간마다 안정판만 확인하며 텔레메트리나 무음 설치 없이 기존 ~/.config/magpie-rust 설정을 보존합니다.",
    "v011ChScript": "CLI 스크립트",
    "v011ChDesktop": "Desktop macOS",
    "v011ChWin": "Windows ZIP",
    "v011UpgradeNote": "언제든 magpie-rust update로 감지된 채널을 확인하고, MAGPIE_RUST_NO_UPDATE_CHECK=1로 자동 확인을 끌 수 있습니다."
  },
  "es": {
    "navOAuthHybrid": "OAuth e híbrido",
    "heroOverlineV2": "Cinturón de 6.7 MiB para suscripciones OAuth y claves API · 17× más ligero · MIT",
    "pageTitle": "Magpie-Rust · Cinturón de 6.7 MiB para suscripciones OAuth y agentes API",
    "heroTagline": "El cinturón de 6.7 MiB para suscripciones OAuth, claves API y modelos locales.",
    "headline": "Sin bloqueos 429 a las 2 AM ni facturas fuera de control. v0.12.2 importa suscripciones oficiales OAuth de Codex, Claude o Gemini en Rust puro con failover híbrido (suscripción primero → clave API de respaldo), renovación proactiva sin duplicados, estado sin PII, cero doble cobro en 5xx y corte móvil.",
    "micro1": "Suscripciones OAuth oficiales + failover híbrido con API",
    "whyLead": "Nuevo en v0.12.2: importación OAuth oficial en Rust puro (Codex, Claude, Gemini) con failover híbrido suscripción → clave API, más un cinturón de 6.7 MiB contra 429 y bucles.",
    "cmpSubOurs": "Importación OAuth en Rust puro (`codex`/`claude`/`gemini` vía `auth import|status|refresh`) + failover híbrido suscripción → clave API + `/api/status` sin PII",
    "cmpWhoOurs": "Desarrolladores que combinan suscripciones OAuth oficiales, claves API, planes (GLM / Kimi / DeepSeek) y modelos locales con un cinturón de 6.7 MiB",
    "v011Title": "Suscripciones OAuth, failover híbrido y actualizaciones por canal",
    "v011Lead": "Nuevo en v0.12.2: importa credenciales oficiales de Codex, Claude o Gemini en Rust puro, prioriza la suscripción con respaldo de clave API y mantén cero PII en logs o /api/status.",
    "v011OAuthTag": "SUSCRIPCIONES OAUTH OFICIALES · CERO PII",
    "v011OAuthTitle": "Renovación proactiva y 401 en vuelo único — nunca expone tokens.",
    "v011OAuthDesc": "Importa credenciales locales de Codex, Claude, Gemini o Magpie original a magpie.json (0600). Tokens, correos y account_id jamás aparecen en stdout, logs, --json ni /api/status. Las renovaciones se serializan por proveedor y se guardan de forma atómica.",
    "v011StateValid": "Válido",
    "v011MetaValid": "expira en 2h · Renovación auto lista",
    "v011StateExpiring": "Por expirar",
    "v011MetaExpiring": "Renovación proactiva en vuelo único",
    "v011StateExpired": "Expirado",
    "v011MetaExpired": "Respaldo API activo · magpie-rust auth import gemini",
    "v011HybridTag": "FAILOVER HÍBRIDO · SUB → API",
    "v011HybridTitle": "Usa primero tu suscripción y salta a claves API ante 429.",
    "v011HybridDesc": "Coloca proveedores OAuth delante de tus claves API en un grupo. Ante 429, cuota agotada o fallo de renovación, el tráfico pasa sin cortes a la clave API con atribución x-magpie-provider exacta y vuelve a la suscripción al recuperarse.",
    "v011UpgradeTag": "ACTUALIZACIÓN POR CANAL · NO SILENCIOSA",
    "v011UpgradeTitle": "magpie-rust update detecta tu canal e imprime el comando exacto.",
    "v011UpgradeDesc": "Comprueba versiones estables cada 24 h sin telemetría, nunca instala en silencio y conserva tu configuración en ~/.config/magpie-rust.",
    "v011ChScript": "Script CLI",
    "v011ChDesktop": "Desktop macOS",
    "v011ChWin": "Windows ZIP",
    "v011UpgradeNote": "Ejecuta magpie-rust update cuando quieras ver tu canal detectado; desactiva avisos con MAGPIE_RUST_NO_UPDATE_CHECK=1."
  },
  "de": {
    "navOAuthHybrid": "OAuth & Hybrid",
    "heroOverlineV2": "6.7 MiB Schutzgurt für OAuth-Abos & API-Keys · 17× kleiner · MIT",
    "pageTitle": "Magpie-Rust · 6.7 MiB Schutzgurt für OAuth-Abos & API-Key-Agenten",
    "heroTagline": "Der 6.7 MiB Schutzgurt für OAuth-Abos, API-Keys & lokale Modelle.",
    "headline": "Keine 429-Ausfälle um 2 Uhr nachts und keine ausufernden Rechnungen. v0.12.2 importiert offizielle Codex-, Claude- und Gemini-OAuth-Abos in reinem Rust mit Hybrid-Failover (Abo zuerst → API-Key-Fallback), proaktivem Single-Flight-Refresh, PII-freiem Status, 5xx-Doppelabrechnungsschutz und Handy-Not-Aus.",
    "micro1": "Offizielle OAuth-Abos + API-Key-Hybrid-Failover",
    "whyLead": "Neu in v0.12.2: Offizieller OAuth-Abo-Import in reinem Rust (Codex, Claude, Gemini) mit Hybrid-Failover (Abo zuerst → API-Key-Fallback) plus 6.7 MiB Schutzgurt gegen 429 und Kostenschleifen.",
    "cmpSubOurs": "OAuth-Import in reinem Rust (`codex`/`claude`/`gemini` per `auth import|status|refresh`) + Abo-zuerst → API-Key-Hybrid-Failover + PII-freies `/api/status`",
    "cmpWhoOurs": "Entwickler, die offizielle OAuth-Abos, API-Keys, Coding-Pläne (GLM / Kimi / DeepSeek) & lokale Modelle mit einem 6.7 MiB Schutzgurt kombinieren",
    "v011Title": "OAuth-Abos, Hybrid-Failover & kanalbewusste Upgrades",
    "v011Lead": "Neu in v0.12.2: Offizielle Codex-, Claude- oder Gemini-Abo-Zugänge in reinem Rust importieren, Abos mit API-Key-Fallback kombinieren und Logs sowie /api/status strikt PII-frei halten.",
    "v011OAuthTag": "OFFIZIELLE OAUTH-ABOS · OHNE PII",
    "v011OAuthTitle": "Proaktiver Ablauf- & Single-Flight-401-Refresh — leakt niemals Tokens.",
    "v011OAuthDesc": "Importiert lokale Zugänge aus Codex, Claude, Gemini oder dem Original-Magpie in 0600 magpie.json. Tokens, E-Mails und account_id erscheinen nie in stdout, Logs, --json oder /api/status. Refreshes laufen serialisiert pro Provider und atomar.",
    "v011StateValid": "Gültig",
    "v011MetaValid": "läuft in 2h ab · Auto-Refresh bereit",
    "v011StateExpiring": "Läuft bald ab",
    "v011MetaExpiring": "Proaktiver Single-Flight-Refresh",
    "v011StateExpired": "Abgelaufen",
    "v011MetaExpired": "API-Fallback aktiv · magpie-rust auth import gemini",
    "v011HybridTag": "HYBRID-FAILOVER · ABO → API",
    "v011HybridTitle": "Zuerst das Abo nutzen, bei 429 nahtlos auf API-Keys ausweichen.",
    "v011HybridDesc": "Setze OAuth-Abos vor API-Key-Provider in einer Routing-Gruppe. Bei 429, erschöpftem Kontingent oder Refresh-Fehler springt der Verkehr mit exakter x-magpie-provider-Zuordnung auf den API-Key und kehrt nach Erholung zurück.",
    "v011UpgradeTag": "KANALBEWUSSTE UPGRADES · NICHT SILENT",
    "v011UpgradeTitle": "magpie-rust update erkennt deinen Installationskanal und zeigt den exakten Befehl.",
    "v011UpgradeDesc": "Prüft alle 24 h stabile Releases ohne Telemetrie, installiert nie still und bewahrt deine ~/.config/magpie-rust Konfiguration.",
    "v011ChScript": "CLI-Skript",
    "v011ChDesktop": "Desktop macOS",
    "v011ChWin": "Windows-ZIP",
    "v011UpgradeNote": "Führe jederzeit magpie-rust update aus, um deinen erkannten Kanal zu prüfen; mit MAGPIE_RUST_NO_UPDATE_CHECK=1 abschaltbar."
  },
  "fr": {
    "navOAuthHybrid": "OAuth & Hybride",
    "heroOverlineV2": "Ceinture de 6.7 MiB pour abonnements OAuth et clés API · 17× plus léger · MIT",
    "pageTitle": "Magpie-Rust · Ceinture de 6.7 MiB pour abonnements OAuth et agents API",
    "heroTagline": "La ceinture de 6.7 MiB pour abonnements OAuth, clés API et modèles locaux.",
    "headline": "Fini les blocages 429 à 2 h du matin et les factures qui dérapent. v0.12.2 importe les abonnements officiels OAuth Codex, Claude ou Gemini en Rust pur avec bascule hybride (abonnement d’abord → secours clé API), rafraîchissement proactif, statut sans PII, protection 5xx et coupe-circuit mobile.",
    "micro1": "Abonnements OAuth officiels + bascule hybride clé API",
    "whyLead": "Nouveau en v0.12.2 : import OAuth officiel en Rust pur (Codex, Claude, Gemini) avec bascule hybride abonnement → clé API, plus une ceinture de 6.7 MiB contre les 429 et les boucles.",
    "cmpSubOurs": "Import OAuth en Rust pur (`codex`/`claude`/`gemini` via `auth import|status|refresh`) + bascule hybride abonnement → clé API + `/api/status` sans PII",
    "cmpWhoOurs": "Développeurs combinant abonnements OAuth officiels, clés API, forfaits (GLM / Kimi / DeepSeek) et modèles locaux avec une ceinture de 6.7 MiB",
    "v011Title": "Abonnements OAuth, bascule hybride et mises à niveau par canal",
    "v011Lead": "Nouveau en v0.12.2 : importez vos identifiants officiels Codex, Claude ou Gemini en Rust pur, privilégiez l’abonnement avec secours API et gardez zéro PII dans les logs ou /api/status.",
    "v011OAuthTag": "ABONNEMENTS OAUTH OFFICIELS · ZÉRO PII",
    "v011OAuthTitle": "Rafraîchissement proactif et 401 sérialisé — ne fuit jamais de jeton.",
    "v011OAuthDesc": "Importe les identifiants locaux Codex, Claude, Gemini ou Magpie dans magpie.json (0600). Jetons, e-mails et account_id n’apparaissent jamais dans stdout, logs, --json ou /api/status. Les rafraîchissements passent par un verrou asynchrone par fournisseur avec écriture atomique.",
    "v011StateValid": "Valide",
    "v011MetaValid": "expire dans 2h · Actualisation auto prête",
    "v011StateExpiring": "Expire bientôt",
    "v011MetaExpiring": "Rafraîchissement proactif sérialisé",
    "v011StateExpired": "Expiré",
    "v011MetaExpired": "Secours API actif · magpie-rust auth import gemini",
    "v011HybridTag": "BASCULE HYBRIDE · ABO → API",
    "v011HybridTitle": "Consommez l’abonnement d’abord, basculez sur clé API en cas de 429.",
    "v011HybridDesc": "Placez les abonnements OAuth devant les clés API dans un groupe. Sur 429, quota épuisé ou échec de rafraîchissement, le trafic passe sans coupure sur votre clé API avec attribution x-magpie-provider exacte et revient sur l’abonnement dès rétablissement.",
    "v011UpgradeTag": "MISE À NIVEAU PAR CANAL · NON SILENCIEUSE",
    "v011UpgradeTitle": "magpie-rust update détecte votre canal et affiche la commande exacte.",
    "v011UpgradeDesc": "Vérifie les versions stables toutes les 24 h sans télémétrie, n’installe jamais silencieusement et préserve votre configuration ~/.config/magpie-rust.",
    "v011ChScript": "Script CLI",
    "v011ChDesktop": "Desktop macOS",
    "v011ChWin": "Windows ZIP",
    "v011UpgradeNote": "Lancez magpie-rust update à tout moment pour voir votre canal détecté ; désactivez via MAGPIE_RUST_NO_UPDATE_CHECK=1."
  }
};
for (const [lang, extra] of Object.entries(v011Strings)) {
  if (translations[lang]) Object.assign(translations[lang], extra);
}
const RELEASE_TAG_URL = "https://github.com/wnzai/magpie-rust/releases/tag/v0.12.2";
const CONSOLE_BUDGET = 8;
const AGENTS = [
  { id: "claude", name: "Claude Code", proto: "anthropic", path: "POST /v1/messages" },
  { id: "codex", name: "Codex", proto: "openai", path: "POST /v1/responses" },
  { id: "opencode", name: "OpenCode", proto: "openai", path: "POST /v1/chat/completions" },
  { id: "gemini", name: "Gemini CLI", proto: "gemini", path: "POST /v1beta/models" }
];
const PROFILES = {
  work: { claude: "group/sub-hybrid", codex: "codex-oauth/gpt-5.3-codex", opencode: "deepseek/deepseek-v4", gemini: "gemini-oauth/gemini-2.5-pro" },
  budget: { claude: "deepseek/deepseek-v4", codex: "deepseek/deepseek-v4", opencode: "ollama/qwen3-coder", gemini: "group/cheap" }
};
const CHOICES = ["group/sub-hybrid", "codex-oauth/gpt-5.3-codex", "openai/gpt-5.5", "deepseek/deepseek-v4", "group/cheap"];
const POOL = ["codex-oauth/gpt-5.3-codex", "openai/gpt-5.5", "deepseek/deepseek-v4"];
const consoleState = {};
function consoleInit() {
  Object.assign(consoleState, {
    profile: "work", routes: { ...PROFILES.work }, live: 0, limited: {}, used: 0, paused: false, next: 0, log: [],
    tokens: { "codex-oauth": 412, openai: 188, deepseek: 96 }, hot: null, cmd: "magpie-rust use work"
  });
}
consoleInit();
const OS_ASSETS = {
  mac: {
    url: "https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-macos-arm64.dmg",
    labelKey: "osDownloadMac",
    metaKey: "osMetaMac"
  },
  win: {
    url: "https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-windows-x64.msi",
    labelKey: "osDownloadWin",
    metaKey: "osMetaWin"
  },
  linux: {
    url: "https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-linux-x64.AppImage",
    labelKey: "osDownloadLinux",
    metaKey: "osMetaLinux"
  }
};


const picker = document.getElementById("language");
const url = new URL(location.href);
const storageKey = "magpie-rust.locale";

let currentLang = "en";
let selectedOs = detectOs();
let selectedTrouble = "expired";

const demoState = {
  mode: "active", // "active" | "paused" | "error"
  gate: "active 0",
  requests: 20,
  blocked: 0,
  entries: [
    { kind: "ok", code: "200", path: "POST /v1/messages", key: "simLogInit1" },
    { kind: "ok", code: "200", path: "POST /v1/responses", key: "simLogInit2" }
  ]
};

function detectOs() {
  const ua = ((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || navigator.userAgent || "").toLowerCase();
  if (ua.includes("win")) return "win";
  if (ua.includes("linux") && !ua.includes("android")) return "linux";
  return "mac";
}

function detectInitialMode() {
  const param = url.searchParams.get("mode");
  if (param === "phone" || param === "desktop") return param;
  const mobileUa = /android|iphone|ipad|ipod|mobile/i.test(navigator.userAgent || "");
  return (window.innerWidth <= 768 || mobileUa) ? "phone" : "desktop";
}

function setDeviceMode(mode) {
  const isPhone = mode === "phone";
  const tabPhone = document.getElementById("tab-phone");
  const tabDesktop = document.getElementById("tab-desktop");
  const panelPhone = document.getElementById("panel-phone");
  const panelDesktop = document.getElementById("panel-desktop");
  tabPhone.setAttribute("aria-selected", String(isPhone));
  tabDesktop.setAttribute("aria-selected", String(!isPhone));
  panelPhone.hidden = !isPhone;
  panelDesktop.hidden = isPhone;
}

function renderOsSelection() {
  const strings = translations[currentLang];
  const asset = OS_ASSETS[selectedOs] || OS_ASSETS.mac;
  for (const dlBtn of document.querySelectorAll("[data-dl-primary]")) {
    dlBtn.href = asset.url;
    dlBtn.textContent = strings[asset.labelKey];
  }
  for (const meta of document.querySelectorAll("[data-dl-meta]")) meta.textContent = strings[asset.metaKey];
  const badge = document.getElementById("os-detected-badge");
  if (badge) badge.textContent = strings.osDetected + " · v0.12.2";
  for (const btn of document.querySelectorAll("[data-os]")) {
    btn.setAttribute("aria-pressed", String(btn.dataset.os === selectedOs));
  }
  for (const card of document.querySelectorAll("[data-dl]")) {
    card.setAttribute("aria-current", String(card.dataset.dl === selectedOs));
  }
}
function renderTrouble() {
  const strings = translations[currentLang];
  const map = {
    expired: ["troubleExpiredHead", "troubleExpiredBody"],
    cert: ["troubleCertHead", "troubleCertBody"],
    control: ["troubleControlHead", "troubleControlBody"]
  };
  const [headKey, bodyKey] = map[selectedTrouble] || map.expired;
  const h = document.getElementById("trouble-heading");
  const b = document.getElementById("trouble-body");
  if (h) h.textContent = strings[headKey];
  if (b) b.textContent = strings[bodyKey];
  for (const btn of document.querySelectorAll("[data-trouble]")) {
    btn.setAttribute("aria-pressed", String(btn.dataset.trouble === selectedTrouble));
  }
}

function renderDemo() {
  const strings = translations[currentLang];
  const stateEl = document.getElementById("sim-state");
  const gateEl = document.getElementById("sim-gate");
  const reqEl = document.getElementById("sim-requests");
  const blkEl = document.getElementById("sim-blocked");
  const pauseBtn = document.getElementById("demo-pause");
  const resumeBtn = document.getElementById("demo-resume");
  const alertBox = document.getElementById("sim-alert");
  const alertText = document.getElementById("sim-alert-text");
  const feedEl = document.getElementById("sim-feed");

  if (!stateEl || !feedEl) return;

  stateEl.classList.remove("is-active", "is-paused", "is-error");
  if (demoState.mode === "active") {
    stateEl.textContent = strings.simStateActive;
    stateEl.classList.add("is-active");
  } else if (demoState.mode === "paused") {
    stateEl.textContent = strings.simStatePaused;
    stateEl.classList.add("is-paused");
  } else {
    stateEl.textContent = strings.simStateError;
    stateEl.classList.add("is-error");
  }

  gateEl.textContent = demoState.gate;
  reqEl.textContent = String(demoState.requests);
  blkEl.textContent = String(demoState.blocked);

  pauseBtn.disabled = demoState.mode === "paused";
  pauseBtn.setAttribute("aria-pressed", String(demoState.mode === "paused"));
  resumeBtn.disabled = demoState.mode === "active";
  resumeBtn.setAttribute("aria-pressed", String(demoState.mode === "active"));

  alertBox.hidden = demoState.mode !== "error";
  alertText.textContent = strings.simErrMsg;

  feedEl.textContent = "";
  for (const item of demoState.entries.slice(0, 5)) {
    const li = document.createElement("li");
    li.className = "sim-entry";
    const code = document.createElement("span");
    code.className = "sim-code " + item.kind;
    code.textContent = item.code;
    const path = document.createElement("code");
    path.textContent = item.path;
    const detail = document.createElement("span");
    detail.className = "sim-detail";
    detail.textContent = strings[item.key];
    li.append(code, path, detail);
    feedEl.append(li);
  }
}

function renderRichText(node, text) {
  node.textContent = "";
  const tokenRe = /(\*\*[^*]+\*\*|`[^`]+`)/g;
  let last = 0;
  for (const m of text.matchAll(tokenRe)) {
    if (m.index > last) {
      node.appendChild(document.createTextNode(text.slice(last, m.index)));
    }
    const raw = m[0];
    const el = document.createElement(raw.startsWith("**") ? "strong" : "code");
    el.textContent = raw.startsWith("**") ? raw.slice(2, -2) : raw.slice(1, -1);
    node.appendChild(el);
    last = m.index + raw.length;
  }
  if (last < text.length) {
    node.appendChild(document.createTextNode(text.slice(last)));
  }
}

function displayLanguage(lang) {
  currentLang = lang;
  const strings = translations[lang];
  document.documentElement.lang = picker.value = lang;
  document.title = strings.pageTitle || ("Magpie-Rust · " + strings.heroTagline);
  document.querySelector('meta[name="description"]').content = strings.intro;
  picker.setAttribute("aria-label", strings.language);
  document.getElementById("theme")?.setAttribute("aria-label", strings.themeToggle);
  for (const node of document.querySelectorAll("[data-i18n]")) {
    if (Object.hasOwn(strings, node.dataset.i18n)) {
      node.textContent = strings[node.dataset.i18n];
    }
  }
  for (const node of document.querySelectorAll("[data-i18n-rich]")) {
    if (Object.hasOwn(strings, node.dataset.i18nRich)) {
      renderRichText(node, strings[node.dataset.i18nRich]);
    }
  }
  for (const image of document.querySelectorAll("[data-alt]")) {
    image.alt = strings[image.dataset.alt];
  }
  for (const link of document.querySelectorAll(".readme")) {
    link.href = link.href.replace(/README[^/]*$/, lang === "en" ? "README.md" : `README.${lang}.md`);
  }
  const dashboard = lang.startsWith("zh") ? "app-dashboard-zh" : lang === "ja" ? "app-dashboard-ja" : "app-dashboard";
  const deskPic = document.getElementById("desktop-shot");
  if (deskPic) {
    const srcEl = deskPic.querySelector("source");
    const imgEl = deskPic.querySelector("img");
    if (srcEl) srcEl.srcset = dashboard + "-dark.png";
    if (imgEl) {
      imgEl.dataset.themedLight = dashboard + "-light.png";
      imgEl.dataset.themedDark = dashboard + "-dark.png";
      imgEl.src = isDarkActive() ? dashboard + "-dark.png" : dashboard + "-light.png";
    }
  }
  syncThemedMedia();
  renderOsSelection();
  renderTrouble();
  renderDemo();
  renderConsole();
  requestAnimationFrame(() => window.__updateCmpFades?.());
  try { localStorage.setItem(storageKey, lang); } catch { /* Storage may be disabled. */ }
}

function isDarkActive() {
  const root = document.documentElement;
  if (root.dataset.theme === "dark") return true;
  if (root.dataset.theme === "light") return false;
  return matchMedia("(prefers-color-scheme: dark)").matches;
}

function syncThemedMedia() {
  const dark = isDarkActive();
  for (const img of document.querySelectorAll("img[data-themed-dark]")) {
    const target = dark ? img.dataset.themedDark : img.dataset.themedLight;
    if (target) img.src = target;
    const pic = img.closest("picture");
    const source = pic && pic.querySelector("source");
    if (source) source.media = dark ? "all" : "not all";
  }
}

let saved;
try { saved = localStorage.getItem(storageKey); } catch { /* Use the URL or English. */ }
const initialLang = [url.searchParams.get("lang"), saved, navigator.language, (navigator.language || "").split("-")[0], "en"]
  .find(lang => lang && Object.hasOwn(translations, lang)) || "en";
setDeviceMode(detectInitialMode());
displayLanguage(initialLang);

document.getElementById("theme")?.addEventListener("click", () => {
  const root = document.documentElement;
  const dark = isDarkActive();
  root.dataset.theme = dark ? "light" : "dark";
  try { localStorage.setItem("magpie.theme", root.dataset.theme); } catch { /* Storage may be disabled. */ }
  syncThemedMedia();
});
matchMedia("(prefers-color-scheme: dark)").addEventListener?.("change", syncThemedMedia);

picker.addEventListener("change", () => {
  displayLanguage(picker.value);
  const current = new URL(location.href);
  current.searchParams.set("lang", picker.value);
  history.replaceState(null, "", current);
});

// Device tabs (click + keyboard ArrowLeft / ArrowRight)
const modeButtons = Array.from(document.querySelectorAll(".mode-btn"));
for (const btn of modeButtons) {
  btn.addEventListener("click", () => setDeviceMode(btn.dataset.mode));
  btn.addEventListener("keydown", (e) => {
    if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
      e.preventDefault();
      const next = modeButtons[(modeButtons.indexOf(btn) + 1) % modeButtons.length];
      setDeviceMode(next.dataset.mode);
      next.focus();
    }
  });
}

// OS selector pills
for (const btn of document.querySelectorAll("[data-os]")) {
  btn.addEventListener("click", () => {
    selectedOs = btn.dataset.os;
    renderOsSelection();
  });
}

// Troubleshooting pills
for (const btn of document.querySelectorAll("[data-trouble]")) {
  btn.addEventListener("click", () => {
    selectedTrouble = btn.dataset.trouble;
    renderTrouble();
  });
}

// Phone fallback actions
const switchToDesktop = document.getElementById("switch-to-desktop");
if (switchToDesktop) {
  switchToDesktop.addEventListener("click", () => {
    setDeviceMode("desktop");
    document.getElementById("tab-desktop")?.focus();
  });
}

const copyDesktopLink = document.getElementById("copy-desktop-link");
if (copyDesktopLink) {
  copyDesktopLink.addEventListener("click", async () => {
    const label = copyDesktopLink.querySelector("[data-i18n]");
    try {
      await navigator.clipboard.writeText(RELEASE_TAG_URL);
      if (label) label.textContent = translations[currentLang].copiedLink;
      setTimeout(() => { if (label) label.textContent = translations[currentLang].copyReleaseLink; }, 1800);
    } catch {
      window.open(RELEASE_TAG_URL, "_blank", "noopener");
    }
  });
}

// Interactive Pause & Resume Demo (100% local in-memory simulation; zero network calls)
document.getElementById("demo-pause")?.addEventListener("click", () => {
  demoState.mode = "paused";
  demoState.gate = "paused 1";
  demoState.blocked += 1;
  demoState.entries.unshift(
    { kind: "block", code: "503", path: "POST /v1/messages", key: "simLogPauseBlock" },
    { kind: "gate", code: "GATE", path: "paused 1", key: "simLogPauseInflight" }
  );
  renderDemo();
});

document.getElementById("demo-resume")?.addEventListener("click", () => {
  demoState.mode = "active";
  demoState.gate = "active 0";
  demoState.requests += 1;
  demoState.entries.unshift(
    { kind: "ok", code: "200", path: "POST /v1/messages", key: "simLogForward" },
    { kind: "gate", code: "GATE", path: "active 0", key: "simLogResume" }
  );
  renderDemo();
});

document.getElementById("demo-send")?.addEventListener("click", () => {
  if (demoState.mode === "active") {
    demoState.requests += 1;
    demoState.entries.unshift({ kind: "ok", code: "200", path: "POST /v1/messages", key: "simLogForward" });
  } else {
    demoState.blocked += 1;
    demoState.entries.unshift({ kind: "block", code: "503", path: "POST /v1/messages", key: "simLogPauseBlock" });
  }
  renderDemo();
});

document.getElementById("demo-error")?.addEventListener("click", () => {
  demoState.mode = "error";
  demoState.gate = "invalid (503)";
  demoState.entries.unshift({ kind: "block", code: "503", path: "POST /pause", key: "simLogError" });
  renderDemo();
});

document.getElementById("demo-recover")?.addEventListener("click", () => {
  demoState.mode = "active";
  demoState.gate = "active 0";
  demoState.entries.unshift({ kind: "gate", code: "GATE", path: "active 0", key: "simLogRecovered" });
  renderDemo();
});

const copyButton = document.querySelector("#copy");
copyButton?.addEventListener("click", async () => {
  const command = document.getElementById("install-cmd").textContent;
  const label = copyButton.querySelector("[data-i18n]");
  try {
    await navigator.clipboard.writeText(command);
    label.textContent = translations[currentLang].copied;
    setTimeout(() => { label.textContent = translations[currentLang].copyInstall; }, 1800);
  } catch {
    location.hash = "install";
  }
});

// Interactive stage (100% local in-memory simulation; zero network calls)

function fill(text, vars) {
  return String(text).replace(/[{](\w+)[}]/g, (_, k) => (vars && k in vars ? vars[k] : ""));
}
function consolePush(kind, code, path, key, vars) {
  consoleState.log.unshift({ kind, code, path, key, vars });
  consoleState.log.length = Math.min(consoleState.log.length, 4);
}
function setCmd(text) {
  consoleState.cmd = text;
  const el = document.getElementById("c-cmd");
  if (el) { el.classList.remove("flash"); void el.offsetWidth; el.classList.add("flash"); }
}
function providerOf(route) {
  if (route.startsWith("group/sub-hybrid")) return POOL[consoleState.live].split("/")[0];
  if (route.startsWith("group/")) return "deepseek";
  return route.split("/")[0];
}
function consoleRequest(repeat, agentId) {
  const a = AGENTS.find((x) => x.id === agentId) || AGENTS[repeat ? 0 : consoleState.next++ % 2];
  const route = consoleState.routes[a.id];
  consoleState.hot = a.id;
  if (consoleState.paused) { consolePush("block", "503", a.path, "cLogPaused"); return renderConsole(); }
  if (repeat) { consolePush("block", "400", a.path, "cLogDup"); return renderConsole(); }
  if (consoleState.used >= CONSOLE_BUDGET) { consolePush("block", "400", a.path, "cLogBudget"); return renderConsole(); }
  consoleState.used += 1;
  const provider = providerOf(route);
  if (provider in consoleState.tokens) consoleState.tokens[provider] += 24;
  const upstreamProto = provider === "anthropic" ? "anthropic" : provider === "gemini" ? "gemini" : "openai";
  if (a.proto !== upstreamProto && a.proto !== "gemini") {
    consolePush("route", "200", a.path, "cLogBridged", { from: a.proto === "openai" ? "OpenAI" : "Anthropic", to: upstreamProto === "openai" ? "OpenAI" : "Anthropic" });
  } else {
    consolePush("ok", "200", a.path, "cLogRouted", { route: route.startsWith("group/") ? POOL[consoleState.live] : route });
  }
  renderConsole();
}
function failover() {
  const from = POOL[consoleState.live];
  consoleState.limited[consoleState.live] = true;
  consoleState.live = Math.min(consoleState.live + 1, POOL.length - 1);
  consoleState.routes.claude = "group/sub-hybrid";
  consolePush("block", "429", from.split("/")[0], "cLogLimited");
  consolePush("route", "200", "POST /v1/messages", "cLogFailover", { to: POOL[consoleState.live] });
  consoleState.tokens[POOL[consoleState.live].split("/")[0]] += 24;
  consoleState.hot = "claude";
  setCmd("magpie-rust claude group/sub-hybrid");
  renderConsole();
}
function renderFlowSvg() {
  const stage = document.getElementById("live-demo");
  if (stage) stage.classList.toggle("is-paused", consoleState.paused);
  const activeAgent = AGENTS.find((x) => x.id === (consoleState.hot || "claude")) || AGENTS[0];
  const aName = document.getElementById("flow-agent-name");
  const aPath = document.getElementById("flow-agent-path");
  const aRoute = document.getElementById("flow-agent-route");
  const hubTag = document.getElementById("flow-hub-tag");
  if (aName) aName.textContent = activeAgent.name;
  if (aPath) aPath.textContent = activeAgent.path.replace(/^POST\s+/, "");
  if (aRoute) aRoute.textContent = consoleState.routes[activeAgent.id] || "group/sub-hybrid";
  if (hubTag) hubTag.textContent = consoleState.paused ? "503 paused" : Object.keys(consoleState.limited).length ? "429 → hopped" : "429 → auto-hop";

  POOL.forEach((_, i) => {
    const node = document.getElementById("p-node-" + i);
    const badge = document.getElementById("p-badge-" + i);
    const wire = document.getElementById("w-p" + i);
    if (!node || !badge || !wire) return;
    node.classList.remove("is-err", "is-ok", "is-live");
    wire.classList.remove("wire-err", "wire-ok");
    if (consoleState.limited[i]) {
      node.classList.add("is-err");
      wire.classList.add("wire-err");
      badge.textContent = "429";
    } else if (i === consoleState.live) {
      const hopped = Object.keys(consoleState.limited).length > 0;
      node.classList.add(hopped ? "is-ok" : "is-live");
      wire.classList.add("wire-ok");
      badge.textContent = hopped ? "200" : "LIVE";
    } else {
      badge.textContent = "READY";
    }
  });
}

let activeAnimId = 0;
function animatePacketAlong(pathId, color, durationMs) {
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const pkt = document.getElementById("flow-pkt");
  const path = document.getElementById(pathId);
  if (!pkt || !path || reduced || consoleState.paused) return Promise.resolve();
  const token = ++activeAnimId;
  const len = path.getTotalLength();
  pkt.setAttribute("fill", color);
  pkt.setAttribute("opacity", "1");
  return new Promise((resolve) => {
    const start = performance.now();
    function step(now) {
      if (token !== activeAnimId || consoleState.paused) {
        pkt.setAttribute("opacity", "0");
        return resolve();
      }
      const p = Math.min(1, (now - start) / durationMs);
      const ease = p < .5 ? 2 * p * p : 1 - Math.pow(-2 * p + 2, 2) / 2;
      const pt = path.getPointAtLength(ease * len);
      pkt.setAttribute("cx", pt.x.toFixed(1));
      pkt.setAttribute("cy", pt.y.toFixed(1));
      if (p < 1) requestAnimationFrame(step);
      else { pkt.setAttribute("opacity", "0"); resolve(); }
    }
    requestAnimationFrame(step);
  });
}

async function runFailoverSequence(isAuto) {
  if (consoleState.paused) return;
  if (consoleState.live >= POOL.length - 1) {
    consoleState.live = 0;
    consoleState.limited = {};
    renderConsole();
  }
  const failIdx = consoleState.live;
  const nextIdx = Math.min(failIdx + 1, POOL.length - 1);
  await animatePacketAlong("w-in", "#2563EB", 420);
  if (consoleState.paused) return;
  await animatePacketAlong("w-p" + failIdx, "#EF4444", 460);
  if (consoleState.paused) return;
  failover();
  await animatePacketAlong("w-p" + nextIdx, "#10B981", 560);
  if (!isAuto) stopAutoLoop();
}

let autoLoopTimer = null;
function stopAutoLoop() {
  if (autoLoopTimer) { clearInterval(autoLoopTimer); autoLoopTimer = null; }
}
function startAutoLoop() {
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  stopAutoLoop();
  setTimeout(() => { if (!consoleState.paused && autoLoopTimer) runFailoverSequence(true); }, 950);
  autoLoopTimer = setInterval(() => {
    if (document.hidden || consoleState.paused) return;
    if (consoleState.live >= 1) {
      consoleState.live = 0;
      consoleState.limited = {};
      renderConsole();
    }
    runFailoverSequence(true);
  }, 4600);
}

function renderConsole() {
  const strings = translations[currentLang];
  const state = document.getElementById("c-state");
  if (!state) return;
  state.textContent = consoleState.paused ? strings.cPaused : strings.cRunning;
  state.classList.toggle("paused", consoleState.paused);
  const breaker = document.getElementById("c-pause");
  breaker.setAttribute("aria-pressed", String(consoleState.paused));
  breaker.setAttribute("aria-label", consoleState.paused ? strings.cResume : strings.cPause);
  document.getElementById("c-breaker-word").textContent = consoleState.paused ? "RESUME" : "PAUSE";
  document.getElementById("p-island").classList.toggle("alert", consoleState.paused);
  const phoneState = document.getElementById("p-state");
  phoneState.textContent = consoleState.paused ? "PAUSED · 503" : "ACTIVE";
  phoneState.classList.toggle("paused", consoleState.paused);
  document.getElementById("c-cmd-text").textContent = consoleState.cmd;

  renderFlowSvg();

  const agents = document.getElementById("c-agents");
  agents.textContent = "";
  for (const a of AGENTS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "agent" + (consoleState.hot === a.id ? " hot" : "");
    btn.dataset.agent = a.id;
    const name = document.createElement("span");
    name.textContent = a.name;
    const route = document.createElement("code");
    route.textContent = consoleState.routes[a.id];
    btn.append(name, route);
    agents.append(btn);
  }
  const chain = document.getElementById("c-chain");
  if (chain) {
    chain.textContent = "";
    POOL.forEach((spec, i) => {
      const li = document.createElement("li");
      li.className = consoleState.limited[i] ? "err" : i === consoleState.live ? "live" : "ok";
      const dot = document.createElement("i");
      const label = document.createElement("span");
      label.textContent = spec;
      const tag = document.createElement("b");
      tag.textContent = consoleState.limited[i] ? "429" : i === consoleState.live ? "LIVE" : "";
      li.append(dot, label, tag);
      chain.append(li);
    });
  }
  for (const btn of document.querySelectorAll("[data-profile]")) {
    btn.setAttribute("aria-pressed", String(btn.dataset.profile === consoleState.profile));
  }
  const quota = document.getElementById("c-quota");
  quota.textContent = "";
  const max = Math.max(...Object.values(consoleState.tokens), 1);
  for (const [name, value] of Object.entries(consoleState.tokens)) {
    const row = document.createElement("div");
    row.className = "q";
    const n = document.createElement("span");
    n.textContent = name;
    const bar = document.createElement("div");
    bar.className = "bar";
    const fillEl = document.createElement("i");
    fillEl.style.width = Math.round((value / max) * 100) + "%";
    bar.append(fillEl);
    const v = document.createElement("span");
    v.textContent = value + "k";
    row.append(n, bar, v);
    quota.append(row);
  }
  const meter = document.getElementById("c-meter");
  meter.textContent = "";
  for (let i = 0; i < CONSOLE_BUDGET; i++) {
    const seg = document.createElement("i");
    if (i < consoleState.used) seg.className = consoleState.used >= CONSOLE_BUDGET ? "full" : consoleState.used >= 6 ? "warn" : "on";
    meter.append(seg);
  }
  document.getElementById("c-budget").textContent = consoleState.used + " / " + CONSOLE_BUDGET;
  const log = document.getElementById("c-log");
  log.textContent = "";
  for (const item of consoleState.log) {
    const li = document.createElement("li");
    const code = document.createElement("span");
    code.className = "code " + item.kind;
    code.textContent = item.code;
    const path = document.createElement("code");
    path.textContent = item.path;
    const detail = document.createElement("span");
    detail.className = "detail";
    detail.textContent = fill(strings[item.key], item.vars);
    li.append(code, path, detail);
    log.append(li);
  }
}
document.getElementById("c-sim429")?.addEventListener("click", () => {
  consoleState.paused = false;
  stopAutoLoop();
  runFailoverSequence(false);
});
document.getElementById("c-agents")?.addEventListener("click", (event) => {
  const btn = event.target.closest("[data-agent]");
  if (!btn) return;
  stopAutoLoop();
  const id = btn.dataset.agent;
  const next = CHOICES[(CHOICES.indexOf(consoleState.routes[id]) + 1) % CHOICES.length];
  consoleState.routes[id] = next;
  consoleState.hot = id;
  setCmd("magpie-rust " + id + " " + next);
  consolePush("gate", "USE", id, "cLogBind", { route: next });
  renderConsole();
});
for (const btn of document.querySelectorAll("[data-profile]")) {
  btn.addEventListener("click", () => {
    stopAutoLoop();
    consoleState.profile = btn.dataset.profile;
    consoleState.routes = { ...PROFILES[consoleState.profile] };
    setCmd("magpie-rust use " + consoleState.profile);
    consolePush("gate", "USE", consoleState.profile, "cLogProfile", { profile: consoleState.profile });
    renderConsole();
  });
}
document.getElementById("c-send")?.addEventListener("click", () => {
  stopAutoLoop();
  consoleRequest(false);
  if (!consoleState.paused) {
    animatePacketAlong("w-in", "#2563EB", 340).then(() => animatePacketAlong("w-p" + consoleState.live, "#10B981", 420));
  }
});
document.getElementById("c-loop")?.addEventListener("click", () => {
  stopAutoLoop();
  consoleRequest(false, "claude");
  if (!consoleState.paused) for (let i = 0; i < 3; i++) consoleRequest(true);
});
document.getElementById("c-pause")?.addEventListener("click", () => {
  consoleState.paused = !consoleState.paused;
  if (consoleState.paused) stopAutoLoop();
  consolePush("gate", "GATE", consoleState.paused ? "paused 1" : "active 0", consoleState.paused ? "cLogPauseOn" : "cLogResume");
  renderConsole();
});
document.getElementById("c-reset")?.addEventListener("click", () => {
  consoleInit();
  consolePush("gate", "INIT", "127.0.0.1:8787", "cLogReset");
  for (const b of document.querySelectorAll("[data-scene]")) b.setAttribute("aria-pressed", "false");
  renderConsole();
  startAutoLoop();
});
for (const btn of document.querySelectorAll("[data-scene]")) {
  btn.addEventListener("click", () => {
    stopAutoLoop();
    const scene = btn.dataset.scene;
    consoleState.paused = false;
    if (scene === "failover") {
      runFailoverSequence(false);
    } else if (scene === "bridge") {
      consoleState.routes.codex = "anthropic/claude-opus-5-5";
      setCmd("magpie-rust codex anthropic/claude-opus-5-5");
      consoleRequest(false, "codex");
      animatePacketAlong("w-in", "#2563EB", 340).then(() => animatePacketAlong("w-p0", "#10B981", 420));
    } else if (scene === "loop") {
      setCmd("magpie-rust status");
      consoleRequest(false, "claude");
      for (let i = 0; i < 3; i++) consoleRequest(true);
    } else {
      consoleState.paused = true;
      setCmd("magpie-rust status  # gate: paused");
      consolePush("gate", "GATE", "paused 1", "cLogPauseOn");
      consoleRequest(false, "codex");
    }
    for (const b of document.querySelectorAll("[data-scene]")) b.setAttribute("aria-pressed", String(b === btn));
  });
}
consolePush("ok", "200", "POST /v1/messages", "cLogRouted", { route: POOL[0] });
renderConsole();
startAutoLoop();

// Live GitHub Star count (10-minute localStorage cache, graceful fallback without ★ placeholder)
(function loadGitHubStars() {
  const els = document.querySelectorAll("[data-gh-stars]");
  if (!els.length) return;
  const CACHE_KEY = "magpie.stars.v1";
  const CACHE_TTL_MS = 10 * 60 * 1000;
  const apply = (n) => {
    const fmt = n >= 1000 ? (n / 1000).toFixed(1).replace(/\.0$/, "") + "k" : String(n);
    for (const el of els) {
      el.textContent = fmt;
      el.hidden = false;
    }
  };
  const fallback = () => {
    for (const el of els) {
      el.textContent = "";
      el.hidden = true;
    }
  };
  try {
    const raw = localStorage.getItem(CACHE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (
        parsed &&
        typeof parsed.count === "number" &&
        Number.isFinite(parsed.count) &&
        typeof parsed.ts === "number" &&
        Date.now() - parsed.ts < CACHE_TTL_MS
      ) {
        apply(parsed.count);
        return;
      }
    }
  } catch {}
  fetch("https://api.github.com/repos/wnzai/magpie-rust", {
    headers: { Accept: "application/vnd.github+json" },
  })
    .then((r) => (r.ok ? r.json() : null))
    .then((d) => {
      if (d && typeof d.stargazers_count === "number") {
        apply(d.stargazers_count);
        try {
          localStorage.setItem(
            CACHE_KEY,
            JSON.stringify({ count: d.stargazers_count, ts: Date.now() })
          );
        } catch {}
      } else {
        fallback();
      }
    })
    .catch(() => {
      fallback();
    });
})();

// Scroll-reveal & count-up metrics (respects prefers-reduced-motion)
(function initMotion() {
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const reveals = document.querySelectorAll(".reveal");
  if (reduced || !("IntersectionObserver" in window)) {
    for (const el of reveals) el.classList.add("in");
    return;
  }
  const revObs = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (e.isIntersecting) { e.target.classList.add("in"); revObs.unobserve(e.target); }
    }
  }, { rootMargin: "0px 0px -8% 0px", threshold: 0.05 });
  for (const el of reveals) revObs.observe(el);

  const counters = document.querySelectorAll(".countup");
  const animateCount = (el) => {
    const target = parseFloat(el.dataset.target || "0");
    const dec = parseInt(el.dataset.decimals || "0", 10);
    const dur = 480;
    const t0 = performance.now();
    function tick(now) {
      const p = Math.min(1, (now - t0) / dur);
      const eased = 1 - Math.pow(1 - p, 3);
      el.textContent = (target * eased).toFixed(dec);
      if (p < 1) requestAnimationFrame(tick);
      else el.textContent = target.toFixed(dec);
    }
    requestAnimationFrame(tick);
  };
  const cntObs = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (e.isIntersecting) { animateCount(e.target); cntObs.unobserve(e.target); }
    }
  }, { threshold: 0.35 });
  for (const el of counters) cntObs.observe(el);
})();

document.getElementById("copy-agent")?.addEventListener("click", async (event) => {
  const label = event.currentTarget.querySelector("[data-i18n]");
  try {
    await navigator.clipboard.writeText(document.getElementById("agent-text").textContent);
    label.textContent = translations[currentLang].copied;
    setTimeout(() => { label.textContent = translations[currentLang].copyPrompt; }, 1800);
  } catch { /* Clipboard may be blocked; the text stays selectable. */ }
});

// v0.12.2 channel-aware upgrade command switcher (100% local in-memory)
(function initUpgradeSwitcher() {
  const UPGRADE_COMMANDS = {
    homebrew: "brew update && brew upgrade wnzai/tap/magpie-rust",
    script: "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- v0.12.2",
    desktop: "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- --desktop v0.12.2",
    cargo: "cargo install --locked --git https://github.com/wnzai/magpie-rust --tag v0.12.2",
    windows: "magpie-rust update   # prints verified Windows ZIP + SHA256 release link"
  };
  const buttons = Array.from(document.querySelectorAll("[data-upgrade-channel]"));
  const codeEl = document.getElementById("upgrade-cmd-code");
  const copyBtn = document.getElementById("copy-upgrade-cmd");
  if (!buttons.length || !codeEl) return;
  for (const btn of buttons) {
    btn.addEventListener("click", () => {
      const ch = btn.dataset.upgradeChannel;
      if (!Object.hasOwn(UPGRADE_COMMANDS, ch)) return;
      codeEl.textContent = UPGRADE_COMMANDS[ch];
      for (const b of buttons) b.setAttribute("aria-pressed", String(b === btn));
    });
  }
  copyBtn?.addEventListener("click", async () => {
    const label = copyBtn.querySelector("[data-i18n]");
    try {
      await navigator.clipboard.writeText(codeEl.textContent);
      if (label) label.textContent = translations[currentLang].copied;
      setTimeout(() => { if (label) label.textContent = translations[currentLang].copyInstall; }, 1800);
    } catch { /* Clipboard may be blocked; text stays selectable. */ }
  });
})();

(function initCmpScrollFades() {
  const wrap = document.getElementById("cmp-wrap");
  const scroller = document.getElementById("cmp-scroll");
  if (!wrap || !scroller) return;
  const update = () => {
    const maxScroll = scroller.scrollWidth - scroller.clientWidth;
    const left = scroller.scrollLeft;
    wrap.classList.toggle("can-scroll-left", maxScroll > 2 && left > 2);
    wrap.classList.toggle("can-scroll-right", maxScroll > 2 && left < maxScroll - 2);
    const firstTh = scroller.querySelector("th:first-child");
    if (firstTh) {
      wrap.style.setProperty("--cmp-sticky-w", `${Math.round(firstTh.getBoundingClientRect().width)}px`);
    }
  };
  scroller.addEventListener("scroll", update, { passive: true });
  window.addEventListener("resize", update, { passive: true });
  if ("ResizeObserver" in window) {
    const ro = new ResizeObserver(update);
    ro.observe(scroller);
    const tbl = scroller.querySelector(".cmp-table");
    if (tbl) ro.observe(tbl);
  }
  window.__updateCmpFades = update;
  update();
})();
