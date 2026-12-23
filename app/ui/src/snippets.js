// Client setup commands, matching the README and `kestrel init` output.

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
      code: `cp ${dir}/codex.config.toml "\${CODEX_HOME:-$HOME/.codex}/kestrel.config.toml"\nexport OPENAI_API_KEY=sk-...\ncodex --profile kestrel   # model: ${model}`,
    },
    {
      id: "opencode",
      title: "OpenCode",
      note: "Chat Completions · Bearer",
      code: `export OPENAI_API_KEY=sk-...\nOPENCODE_CONFIG=${dir}/opencode.json opencode   # model: kestrel/${model}`,
    },
  ];
}
