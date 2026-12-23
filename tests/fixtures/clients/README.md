# Client request fixtures

Captured on 2026-12-22 by pointing each client at Magpie-Rust in front of a local
mock upstream and asking it to read a file, which forces one tool call:

| Fixture | Client | API | Auth |
| --- | --- | --- | --- |
| `claude_code_*` | Claude Code 2.1.332 | Anthropic Messages, `POST /v1/messages?beta=true` | `x-api-key` |
| `codex_*` | codex-cli 0.179.0 (`wire_api = "responses"`) | OpenAI Responses, `POST /v1/responses` | `Authorization: Bearer` |
| `opencode_*` | opencode 1.19.6 (`@ai-sdk/openai-compatible`) | OpenAI Chat Completions, `POST /v1/chat/completions` | `Authorization: Bearer` |

`*_first.json` is the first turn (all `stream: true`, with tool definitions).
`*_tool_result.json` is the follow-up that carries the tool output back
(`tool_result`, `function_call_output`, or a `tool` message). The `.sse` files
are the mock upstream's streamed replies, including the tool call itself.

System prompts and most tool definitions were cut down to keep the files
small. Paths, session IDs, and device IDs were replaced with placeholders.
Request field names, nesting, headers, and paths are what the clients sent.
