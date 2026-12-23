// Mock backend state used by unit tests and screenshots. Shapes match
// GET /api/status (alias /kestrel/status) from the magpie-rust gateway.
const now = Date.UTC(2026, 11, 22, 9, 30, 0);

export const mockStatus = {
  version: "0.7.3",
  upstreams: [
    { url: "https://api.anthropic.com/", reachable:true, connect_ms:24 },
    { url: "https://api.deepseek.com/", reachable:true, connect_ms:32 },
  ],
  current_upstream:"https://api.deepseek.com/",
  gate: "active",
  failover_count:2,
  failovers:[
    { time_unix_ms:now-42000, from:"https://api.anthropic.com", to:"https://api.openai.com", reason:"http_503" },
    { time_unix_ms:now-12000, from:"https://api.anthropic.com", to:"https://api.deepseek.com", reason:"http_429" },
  ],
  uptime_s: 1384,
  config: {
    listen: "127.0.0.1:8787",
    upstream: "https://api.anthropic.com/",
    max_request_bytes: 1048576,
    max_task_requests: 32,
    max_task_input_bytes: 8388608,
    duplicate_window_ms: 2000,
    max_identical_requests: 3,
    max_attempts: 1,
    retries: 0,
  },
  upstream: { reachable: true, target: "api.anthropic.com:443", connect_ms: 18.4, error: null, checked_unix_ms: now },
  latency: { samples: 41, p50_ms: 412.6, p99_ms: 2310.2 },
  tasks: [
    { id: "refactor-42", number: 1, requests: { used: 29, limit: 32, remaining: 3 }, input_bytes: { used: 3120000, limit: 8388608, remaining: 5268608 }, output_bytes: 182340, model_tokens: { input: 812000, output: 41200, total: null } },
    { id: "docs-pass", number: 2, requests: { used: 9, limit: 32, remaining: 23 }, input_bytes: { used: 920000, limit: 8388608, remaining: 7468608 }, output_bytes: 40210, model_tokens: { input: 210000, output: 9100, total: null } },
    { id: "loop-test", number: 3, requests: { used: 32, limit: 32, remaining: 0 }, input_bytes: { used: 2050000, limit: 8388608, remaining: 6338608 }, output_bytes: 12000, model_tokens: { input: 90000, output: 2000, total: null } },
  ],
  recent_requests: [
    { time_unix_ms: now - 9000, method: "POST", path: "/v1/messages", status: 200, duration_ms: 1840.2, blocked: false, reason: null, task: "refactor-42" },
    { time_unix_ms: now - 7000, method: "POST", path: "/v1/responses", status: 200, duration_ms: 412.6, blocked: false, reason: null, task: "docs-pass" },
    { time_unix_ms: now - 5000, method: "POST", path: "/v1/chat/completions", status: 400, duration_ms: 0.21, blocked: true, reason: "task_requests_exceeded", task: "loop-test" },
    { time_unix_ms: now - 3000, method: "POST", path: "/v1/messages", status: 400, duration_ms: 0.18, blocked: true, reason: "duplicate_request", task: "refactor-42" },
    { time_unix_ms: now - 1000, method: "POST", path: "/v1/messages", status: 200, duration_ms: 2310.2, blocked: false, reason: null, task: "refactor-42" },
  ],
  providers: [
    { name: "anthropic", protocol: "anthropic", base_url: "https://api.anthropic.com", models: ["claude-opus-5-5", "claude-sonnet-5-5"], priority: 10, weight: 1, enabled: true, api_key_configured: true, api_key_source: "env:ANTHROPIC_API_KEY", api_key_env: "ANTHROPIC_API_KEY" },
    { name: "openai", protocol: "openai-responses", base_url: "https://api.openai.com", models: ["gpt-5.5", "gpt-5.2"], priority: 20, weight: 1, enabled: true, api_key_configured: true, api_key_source: "env:OPENAI_API_KEY", api_key_env: "OPENAI_API_KEY" },
    { name: "deepseek", protocol: "openai", base_url: "https://api.deepseek.com", models: ["deepseek-v4"], priority: 30, weight: 1, enabled: true, api_key_configured: true, api_key_source: "env:DEEPSEEK_API_KEY", api_key_env: "DEEPSEEK_API_KEY" },
    { name: "ollama", protocol: "openai", base_url: "http://127.0.0.1:11434", models: ["qwen3-coder"], priority: 90, weight: 1, enabled: false, api_key_configured: false, api_key_source: "none", api_key_env: null },
  ],
  groups: [
    { name: "opus-pool", strategy: "failover", targets: [
      { provider: "anthropic", model: "claude-opus-5-5", spec: "anthropic/claude-opus-5-5" },
      { provider: "openai", model: "gpt-5.5", spec: "openai/gpt-5.5" },
      { provider: "deepseek", model: "deepseek-v4", spec: "deepseek/deepseek-v4" },
    ] },
    { name: "cheap", strategy: "round-robin", targets: [
      { provider: "deepseek", model: "deepseek-v4", spec: "deepseek/deepseek-v4" },
      { provider: "ollama", model: "qwen3-coder", spec: "ollama/qwen3-coder" },
    ] },
  ],
  profiles: [
    { name: "budget", active: false, agent_routes: { claude: "group/cheap", codex: "deepseek/deepseek-v4" }, saved_unix_ms: now - 86400000 },
    { name: "work", active: true, agent_routes: { claude: "group/opus-pool", codex: "openai/gpt-5.5", opencode: "deepseek/deepseek-v4", gemini: "group/cheap" }, saved_unix_ms: now - 3600000 },
  ],
  active_profile: "work",
  agent_routes: { claude: "group/opus-pool", codex: "openai/gpt-5.5", opencode: "deepseek/deepseek-v4", gemini: "group/cheap" },
  usage_ledger: {
    totals: { requests: 184, success: 176, errors: 8, status_429: 5, status_503: 2, failovers: 7, input_tokens: 1112000, output_tokens: 52300, estimated_input_tokens: 0, estimated_output_tokens: 0, input_bytes: 6090000, output_bytes: 234550 },
    by_provider: {
      anthropic: { requests: 96, success: 89, errors: 7, status_429: 5, status_503: 2, failovers: 0, input_tokens: 690000, output_tokens: 33100, input_bytes: 3100000, output_bytes: 150000 },
      openai: { requests: 52, success: 52, errors: 0, status_429: 0, status_503: 0, failovers: 2, input_tokens: 262000, output_tokens: 12100, input_bytes: 1700000, output_bytes: 52000 },
      deepseek: { requests: 36, success: 35, errors: 1, status_429: 0, status_503: 0, failovers: 5, input_tokens: 160000, output_tokens: 7100, input_bytes: 1290000, output_bytes: 32550 },
    },
    by_group: { "opus-pool": { requests: 120, success: 116, errors: 4, status_429: 5, status_503: 2, failovers: 7, input_tokens: 830000, output_tokens: 40200 } },
    by_agent: {
      claude: { requests: 120, input_tokens: 830000, output_tokens: 40200 },
      codex: { requests: 52, input_tokens: 262000, output_tokens: 12100 },
      opencode: { requests: 12, input_tokens: 20000, output_tokens: 0 },
    },
    jsonl_path: "~/.config/magpie-rust/usage.jsonl",
    state_path: "~/.config/magpie-rust/usage-state.json",
  },
};

export const mockSetup = {
  configured: true,
  upstream: "https://api.anthropic.com",
  listen: "127.0.0.1:8787",
  model: "gpt-5.5",
  configDir: "~/.config/magpie-rust",
  settings: { max_request_bytes: 1048576, max_task_requests: 32, max_task_input_bytes: 8388608, duplicate_window_ms: 2000, max_identical_requests: 3, max_attempts: 1, retries: 0 },
};

export const runningMock = { clients: {claude:true, codex:true, opencode:true}, setup: mockSetup, running: true, status: mockStatus };
export const firstRunMock = { setup: { ...mockSetup, configured: false, upstream: "" }, running: false, status: null };
