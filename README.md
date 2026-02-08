# GrandCentral

Multi-agent orchestration system inspired by Steve Yegge's [Gas Town](https://github.com/steveyegge/gastown) (Jan 2026). Routes tasks across LLM providers with cost-based routing and Git-only state management. See [DESIGN.md](DESIGN.md) for how GrandCentral relates to Gas Town.

## Architecture

```
                 ┌──────────────────────┐
                 │   Bun Dashboard      │
                 │   (Hono :3000)       │
                 └──────────┬───────────┘
                            │ HTTP
                 ┌──────────▼───────────┐
                 │  Rust Orchestrator    │
                 │  (Axum :8080)        │
                 │                      │
                 │  Router ─► Workers   │
                 │    │                 │
                 │  GitStateManager     │
                 └──┬───────┬───────┬──┘
                    │       │       │
               ┌────▼──┐ ┌─▼────┐ ┌▼───────┐
               │Ollama │ │Deep- │ │Claude  │
               │(free) │ │Infra │ │(prem.) │
               │:11434 │ │(cheap│ │API     │
               └───────┘ └──────┘ └────────┘

         Git Repo (state store)
         ├── main
         └── task/{uuid}        ← one branch per task
              ├── task.json     ← metadata + status
              ├── prompt.md     ← input
              └── response.md   ← LLM output
```

## Quick Start

### 1. Start the orchestrator

```bash
cd GrandCentral
cargo run
```

This initializes a Git repo at `./gc-state` for task state and starts the API on port 8080.

### 2. Start the dashboard

```bash
cd scripts
bun install
bun run dashboard
```

Open http://localhost:3000 (or http://127.0.0.1:3000).

### 3. Create a task

Via CLI:

```bash
bun run cli create -d "Explain async in Rust" --prompt "Explain how async/await works in Rust" -p ollama
```

Via API:

```bash
curl -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d '{"description":"Explain async","prompt":"Explain how async/await works in Rust","provider":"ollama"}'
```

Or use the dashboard web UI.

## Configuration

### Providers (`config/providers.toml`)

```toml
[ollama]
enabled = true
base_url = "http://localhost:11434"
default_model = "qwen2.5-coder:14b"
cost_tier = "free"

[deepinfra]
enabled = true
base_url = "https://api.deepinfra.com/v1/openai"
default_model = "deepseek-ai/DeepSeek-V3.2"
cost_tier = "cheap"
api_key_env = "DEEPINFRA_API_KEY"

[claude]
enabled = true
base_url = "https://api.anthropic.com/v1"
default_model = "claude-sonnet-4-5-20250929"
cost_tier = "premium"
api_key_env = "ANTHROPIC_API_KEY"
```

### Environment variables

```bash
export DEEPINFRA_API_KEY=...    # Required for DeepInfra
export ANTHROPIC_API_KEY=...    # Required for Claude
```

Ollama requires no API key (local).

### Cost-based routing

When no provider is specified, the router picks the cheapest healthy provider:

1. **Ollama** (free) -- tried first
2. **DeepInfra** (cheap) -- fallback
3. **Claude** (premium) -- last resort

Specify a provider explicitly to override: `-p claude`.

### Adding a new OpenAI-compatible provider

Any service with a `/chat/completions` endpoint works. Add a section to `providers.toml`:

```toml
[together]
enabled = true
base_url = "https://api.together.xyz/v1"
default_model = "meta-llama/Llama-3-70b-chat-hf"
cost_tier = "cheap"
api_key_env = "TOGETHER_API_KEY"
```

The orchestrator automatically routes it through the OpenAI-compatible provider implementation.

### DeepInfra models available

| Model | Use Case |
|-------|----------|
| `deepseek-ai/DeepSeek-V3.2` | Default -- general coding/reasoning |
| `Qwen/Qwen3-Coder-480B-A35B-Instruct-Turbo` | Heavy coding (256K context) |
| `nvidia/Nemotron-3-Nano-30B-A3B` | Lightweight/fast |
| `zai-org/GLM-4.7-Flash` | Fast inference (200K context) |
| `Qwen/Qwen3-235B-A22B-Instruct-2507` | Complex reasoning |

## API Reference

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| POST | `/tasks` | Create task |
| GET | `/tasks` | List tasks (optional `?status=queued`) |
| GET | `/tasks/{id}` | Get task detail + response |
| POST | `/tasks/{id}/cancel` | Cancel a task |
| GET | `/providers` | List providers + health status |
| GET | `/workers` | Worker pool status |

### Create task payload

```json
{
  "description": "Add error handling",
  "prompt": "Add proper error handling to the auth module",
  "provider": "deepinfra",
  "model": "deepseek-ai/DeepSeek-V3.2"
}
```

`provider` and `model` are optional. Omit both for cost-based auto-routing.

## CLI

```bash
cd scripts

# Create a task
bun run cli create -d "Add tests" --prompt "Write unit tests for auth.rs" -p ollama

# Create with specific model
bun run cli create -d "Explain code" --prompt "Explain this module" -p deepinfra -m deepseek-ai/DeepSeek-V3.2

# List all tasks
bun run cli list

# List by status
bun run cli list -s completed

# Get task detail
bun run cli get -t <task-id>

# List providers
bun run cli providers

# Worker status
bun run cli workers
```

## CLI Options

```
--port, -p     Orchestrator port (default: 8080)
--repo, -r     Git state repo path (default: ./gc-state)
--config, -c   Provider config path (default: ./config/providers.toml)
--workers, -w  Worker count (default: 2)
```

## Git State Model

All task state lives in Git -- no database.

- **Create task** -- new branch `task/{uuid}` with `task.json` + `prompt.md`
- **Update status** -- commit to the task branch
- **Write response** -- commit `response.md` to the task branch
- **Archive** -- merge branch to main, delete branch
- **List tasks** -- enumerate `task/*` branches

Each status transition is a Git commit, giving full audit history.

## Project Structure

```
GrandCentral/
├── Cargo.toml                          # Workspace root
├── config/
│   └── providers.toml                  # Provider configuration
├── crates/
│   ├── gitstate/                       # Git-based state management
│   │   └── src/
│   │       ├── lib.rs                  # GitStateManager (14 tests)
│   │       └── task.rs                 # Task model + serialization
│   ├── providers/                      # LLM provider trait + impls
│   │   └── src/
│   │       ├── lib.rs                  # Provider trait, build_providers()
│   │       ├── ollama.rs               # Ollama (/api/generate)
│   │       ├── openai.rs               # OpenAI-compatible (DeepInfra, etc.)
│   │       └── claude.rs               # Anthropic Messages API
│   └── orchestrator/                   # HTTP API + worker pool
│       └── src/
│           ├── main.rs                 # Entry point, config loading
│           ├── api.rs                  # Axum route handlers
│           ├── router.rs               # Cost-based provider routing
│           └── worker.rs               # Task worker pool
└── scripts/                            # Bun tooling
    ├── package.json
    └── src/
        ├── cli.ts                      # CLI tool
        └── dashboard/
            └── server.ts               # Hono web dashboard
```

## Testing

```bash
cargo test
```

Runs 14 gitstate tests covering:

- Task creation, retrieval, listing
- Status updates and filtering
- Response writing and completion
- Task failure with error messages
- Task archival (merge + branch deletion)
- Concurrent task creation (5 parallel branches)
- Serialization roundtrips

## Future

- **Agentic mode** -- Claude tool-use loops for coding tasks in Git worktrees
- **Kubernetes deployment** -- Dockerfiles + Helm chart
- **Zed MCP integration** -- Create tasks from the editor
