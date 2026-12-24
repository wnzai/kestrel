// Client setup commands, matching the README and `magpie-rust init` output.

export function snippets({ listen, model, configDir }) {
  const base = `http://${listen}`;
  const dir = configDir || "~/.config/magpie-rust";
  return [
    {
      id: "claude",
      title: "Claude Code",
      note: "Anthropic Messages · x-api-key",
      code: `export ANTHROPIC_BASE_URL=${base}\nexport ANTHROPIC_API_KEY=sk-ant-...\nclaude`,
    },
    {
      id: "codex",
      title: "Codex",
      note: "OpenAI Responses · Bearer",
      code: `cp ${dir}/codex.config.toml "\${CODEX_HOME:-$HOME/.codex}/magpie-rust.config.toml"\nexport OPENAI_API_KEY=sk-...\ncodex --profile magpie-rust   # model: ${model}`,
    },
    {
      id: "opencode",
      title: "OpenCode",
      note: "Chat Completions · Bearer",
      code: `export OPENAI_API_KEY=sk-...\nOPENCODE_CONFIG=${dir}/opencode.json opencode   # model: magpie-rust/${model}`,
    },
    {
      id: "gemini",
      title: "Gemini CLI",
      note: "Gemini API · GOOGLE_GEMINI_BASE_URL",
      code: `export GOOGLE_GEMINI_BASE_URL=${base}\nexport GEMINI_API_KEY=magpie-rust-local\ngemini`,
    },
  ];
}
