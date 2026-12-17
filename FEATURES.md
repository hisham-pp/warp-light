# Warp Light — Feature Checklist

Uncheck any feature you want removed from the application.

## Core Terminal
- [x] **Local terminal & shells** — PTY, shell selector, WSL, Windows MSYS2, custom shells
- [x] **Command blocks** — grouped output, copy, bookmark, block search, mouse/alt-screen reporting
- [x] **Input editor** — multiline editing, syntax highlighting, Vim & Emacs keybindings
- [x] **Completions & history** — autosuggestions, native/classic completions, command corrections, `Ctrl+R` history search
- [x] **Prompt & context chips** — custom/PS1 prompt, git/directory/Node chips, chip editor
- [x] **GPU renderer & protocols** — wgpu/WGSL rendering, ligatures, Kitty/iTerm images, hyperlinks, OSC notifications
- [x] **SSH & remote server** — SSH warpification, drag-and-drop, persistent remote daemon (`remote_server`)

## Desktop & TUI Shell
- [x] **Tabs, splits & workspaces** — split panes, vertical/grouped/pinned tabs, sync inputs, undo close
- [x] **Themes & appearance** — built-in themes, custom theme creator, zoom, compact/zen mode
- [x] **Settings & importers** — `settings.toml` hot-reload, iTerm2/Alacritty config import
- [x] **Launch & tab configs** — saved window layouts and TOML tab templates
- [x] **Command palette & search** — action/file/navigation palettes, global search, Tantivy search
- [x] **OS integrations** — Quake mode hotkey, default terminal toggle, login item, prevent sleep
- [x] **Headless TUI (`warp_tui`)** — standalone terminal UI front-end

## Built-in IDE & Notebooks
- [x] **File tree & projects** — project explorer sidebar and repo management
- [x] **Code editor & LSP** — tabbed file editor, tree-sitter highlighting, find references, language servers
- [x] **Code review & Git UI** — diff viewer, hunk revert, inline review comments, commit/push/PR actions
- [x] **Notebooks & Markdown** — interactive notebooks, Mermaid diagrams, Jupyter `.ipynb` viewer

## Local Scripting & Workflows
- [x] **Local workflows & aliases** — saved parameterized commands and workflow aliases
- [x] **Env vars & external secrets** — env var collections, 1Password (`op`) and LastPass (`lpass`) CLI integration
- [x] **Local control (`warpctrl`)** — local socket/HTTP API for scripting tabs, windows, and settings

## AI & Agents
- [x] **Agent Mode & Warp AI panel** — inline/panel AI chat, `@` context, slash commands, checkpoints/rewind
- [x] **Agent tools** — grep/file tools, LSP tool, web search/fetch, diff patching
- [x] **Computer use & video recording** — UI automation, MCP computer-use server, screen recording
- [x] **Codebase indexing** — local/remote embeddings and repo outlines
- [x] **Knowledge, rules, skills & memories** — project rules, skills discovery, AI memories/facts
- [x] **MCP support** — MCP servers, `.mcp.json`, OAuth, MCP gallery
- [x] **BYO models & subscriptions** — custom endpoints/routers, API keys, AWS Bedrock, ChatGPT/SuperGrok/Gemini Enterprise
- [x] **Third-party CLI agents** — Claude Code / Codex / OpenCode / Gemini CLI wrappers, orchestration, usage tracking
- [x] **Voice input** — microphone capture and transcription

## Cloud, Accounts & Enterprise
- [x] **Login & accounts** — Firebase authentication, browser login, anonymous user, tab-bar avatar
- [x] **Warp Drive & sync** — cloud notebooks/workflows/prompts, "Shared with me", settings cloud sync
- [x] **Session & block sharing** — live shared terminal/agent sessions, ACLs, block permalinks
- [x] **Teams & identity** — team workspaces, team API keys, named agents, workload federation
- [x] **Billing, pricing & referrals** — subscription plans, usage/credit banners, referral rewards
- [x] **Oz cloud agents & CLI** — `oz` CLI, cloud environments/runners, Docker sandboxes, managed secrets, preview proxy

## Telemetry, Updates & Misc
- [x] **Telemetry & diagnostics** — analytics queues, OpenTelemetry, Windows antivirus scan, install-detection server
- [x] **Crash reporting & recovery** — Sentry, minidump handler, crash recovery process
- [x] **Server experiments** — remote A/B experiment flags
- [x] **Autoupdate & changelog** — updater checks and changelog UI
- [x] **Onboarding & promo UI** — welcome slides, tips, Resource Center, feature launch modals, Figma/PR chips
- [x] **Extra targets & profiling** — proprietary channel bins (`stable`/`preview`/`dev`/`local`), WASM server/code, `dhat`/`pprof`
