# GrandCentral FAQ

## Zed Integration

### How do I use GrandCentral from Zed?

Three ways, from simplest to most integrated:

**1. CLI in Zed's terminal (works now)**

Open a terminal panel in Zed and run commands directly:

```bash
cd /Users/jwen/workspace/ml/GrandCentral/scripts

# Create a task
bun run cli create -d "Add error handling" --prompt "Add error handling to auth.rs" -p ollama

# Check results
bun run cli list -s completed
bun run cli get -t <task-id>
```

**2. Zed terminal tasks (works now, keybindable)**

Create `.zed/tasks.json` in your project root to get GrandCentral commands in Zed's task runner. See the next question for setup.

**3. MCP context server (planned)**

A future MCP server will allow Zed's agent to interact with GrandCentral directly via `@grandcentral` context. Not yet implemented.

### How do I set up Zed terminal tasks for GrandCentral?

Create a `.zed/tasks.json` file in your project directory:

```json
[
  {
    "label": "GC: Create task (Ollama)",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral/scripts && bun run cli create -d \"$ZED_CUSTOM_DESCRIPTION\" --prompt \"$ZED_CUSTOM_PROMPT\" -p ollama",
    "use_new_terminal": true,
    "reveal": "always"
  },
  {
    "label": "GC: Create task (DeepInfra)",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral/scripts && bun run cli create -d \"$ZED_CUSTOM_DESCRIPTION\" --prompt \"$ZED_CUSTOM_PROMPT\" -p deepinfra",
    "use_new_terminal": true,
    "reveal": "always"
  },
  {
    "label": "GC: Create task (Claude)",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral/scripts && bun run cli create -d \"$ZED_CUSTOM_DESCRIPTION\" --prompt \"$ZED_CUSTOM_PROMPT\" -p claude",
    "use_new_terminal": true,
    "reveal": "always"
  },
  {
    "label": "GC: List tasks",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral/scripts && bun run cli list",
    "use_new_terminal": false,
    "reveal": "always"
  },
  {
    "label": "GC: List completed",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral/scripts && bun run cli list -s completed",
    "use_new_terminal": false,
    "reveal": "always"
  },
  {
    "label": "GC: Check providers",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral/scripts && bun run cli providers",
    "use_new_terminal": false,
    "reveal": "always"
  },
  {
    "label": "GC: Start orchestrator",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral && cargo run",
    "use_new_terminal": true,
    "reveal": "always"
  },
  {
    "label": "GC: Start dashboard",
    "command": "cd /Users/jwen/workspace/ml/GrandCentral/scripts && bun run dashboard",
    "use_new_terminal": true,
    "reveal": "always"
  }
]
```

Access these via Zed's task runner: `cmd+shift+t` (or your configured keybinding), then search for "GC:".

### Will there be a Zed MCP integration?

Planned for a future release. The MCP server would:

- Expose GrandCentral tasks as context resources in Zed's agent
- Allow creating tasks via `@grandcentral create "prompt"` in agent chat
- Show task status and responses inline

The REST API at `localhost:8080` is already designed to support this -- the MCP server would be a thin wrapper.

---

## Providers

### How does cost-based routing work?

When you create a task without specifying a provider, the router picks the cheapest healthy one:

1. **Ollama** (free) -- checked first
2. **DeepInfra** (cheap) -- fallback if Ollama is down
3. **Claude** (premium) -- last resort

The router calls each provider's health check endpoint in cost order and uses the first one that responds.

### What if Ollama is not running?

The router automatically falls back to the next cheapest provider. If you have `DEEPINFRA_API_KEY` set, tasks go to DeepInfra. Otherwise, they go to Claude (if `ANTHROPIC_API_KEY` is set). If no providers are available, the task fails with an error message.

### How do I force a specific provider or model?

Via CLI:

```bash
# Specific provider
bun run cli create -d "task" --prompt "prompt" -p claude

# Specific provider + model
bun run cli create -d "task" --prompt "prompt" -p deepinfra -m "Qwen/Qwen3-Coder-480B-A35B-Instruct-Turbo"
```

Via API:

```bash
curl -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d '{"description":"task","prompt":"prompt","provider":"claude","model":"claude-opus-4-6"}'
```

Via dashboard: select provider and model from the dropdowns before submitting.

### How do I add a new OpenAI-compatible provider?

Add a section to `config/providers.toml`:

```toml
[together]
enabled = true
base_url = "https://api.together.xyz/v1"
default_model = "meta-llama/Llama-3-70b-chat-hf"
cost_tier = "cheap"
api_key_env = "TOGETHER_API_KEY"
```

Set the environment variable and restart the orchestrator. Any name that isn't `ollama` or `claude` is automatically handled as an OpenAI-compatible provider.

### What DeepInfra models are available?

These are configured in the dashboard dropdown:

| Model ID | Description |
|----------|-------------|
| `deepseek-ai/DeepSeek-V3.2` | Default. General coding and reasoning |
| `Qwen/Qwen3-Coder-480B-A35B-Instruct-Turbo` | Heavy coding tasks (256K context) |
| `nvidia/Nemotron-3-Nano-30B-A3B` | Fast, lightweight tasks |
| `zai-org/GLM-4.7-Flash` | Fast inference (200K context) |
| `Qwen/Qwen3-235B-A22B-Instruct-2507` | Complex reasoning |

You can use any model hosted on DeepInfra by passing it via `-m` flag -- you're not limited to this list.

---

## Operations

### Where is task state stored?

In a bare Git repository at `./gc-state` (relative to where you run the orchestrator). Each task is a branch named `task/{uuid}` containing:

- `task.json` -- metadata (description, provider, model, status, timestamps)
- `prompt.md` -- the input prompt
- `response.md` -- the LLM response (added when complete)

### How do I inspect a task's Git history?

```bash
cd gc-state

# List all task branches
git branch | grep task/

# View commits on a task branch
git log task/<uuid> --oneline

# Read the response
git show task/<uuid>:response.md

# Read the original prompt
git show task/<uuid>:prompt.md

# See the task metadata
git show task/<uuid>:task.json
```

### How do I clean up old tasks?

**Via the API (recommended):**

Completed tasks can be archived, which merges the branch to main and deletes it. This is exposed in the `GitStateManager::archive_task()` method but not yet as an API endpoint.

**Manually:**

```bash
cd gc-state
git branch -D task/<uuid>
```

**Bulk cleanup:**

```bash
cd gc-state
# Delete all completed task branches
for branch in $(git branch | grep task/); do
  status=$(git show "$branch":task.json | grep '"status"' | head -1)
  if echo "$status" | grep -q completed; then
    git branch -D "$branch"
  fi
done
```

### How do I change the number of workers?

```bash
cargo run -- --workers 4
```

Default is 2. Workers poll for queued tasks every 2 seconds.

### What ports does GrandCentral use?

| Port | Service | Configurable |
|------|---------|-------------|
| 8080 | Rust orchestrator (Axum) | `cargo run -- --port 9090` |
| 3000 | Bun dashboard (Hono) | `PORT=4000 bun run dashboard` |
| 11434 | Ollama (external) | Set in `providers.toml` |

### How do I run the orchestrator in the background?

```bash
cd GrandCentral
cargo run &> gc.log &
echo $! > gc.pid

# To stop later
kill $(cat gc.pid)
```

### Can I change the state repo location?

```bash
cargo run -- --repo /path/to/custom/state
```

The orchestrator creates the repo if it doesn't exist, or opens it if it does.

---

## Troubleshooting

### Dashboard says "UNREACHABLE"

The orchestrator isn't running on port 8080. Start it first:

```bash
cd GrandCentral && cargo run
```

### LibreWolf can't connect to localhost:3000

macOS blocks local network access by default. Go to **System Settings > Privacy & Security > Local Network** and enable access for LibreWolf. Alternatively, try `http://127.0.0.1:3000`.

### Task stuck in "queued" status

Check that at least one provider is healthy:

```bash
curl http://localhost:8080/providers
```

If all show `"healthy": false`, either start Ollama or set API keys for DeepInfra/Claude.

### "No available provider" error

The provider specified in the task doesn't exist or isn't configured. Check `config/providers.toml` and ensure the relevant API key environment variable is set.
