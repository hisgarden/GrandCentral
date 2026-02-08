# GrandCentral

**Git-Centric LLM Task Orchestrator**

GrandCentral is a lightweight orchestrator that manages LLM (Large Language Model) tasks using Git as its state management layer. It's designed to be simple, sustainable, and cost-conscious—like a train station rather than a gold rush boomtown.

```mermaid
flowchart TD
    subgraph UI["User Interface"]
        Dashboard["Web Dashboard<br/>localhost:3000"]
        CLI["CLI Tool<br/>scripts/cli.ts"]
    end

    UI --> API["Orchestrator API<br/>localhost:8080"]
    
    API --> Router["Cost-Based Router"]
    
    Router --> Ollama["Ollama<br/>Local (Free)"]
    Router --> DeepInfra["DeepInfra<br/>Cheap API"]
    Router --> Claude["Claude<br/>Premium API"]
    
    API --> Worker["Worker Pool<br/>2 concurrent workers"]
    
    Worker --> GitState["Git State Manager"]
    
    GitState --> StateRepo["Git Repository<br/>gc-state/"]
    
    StateRepo -.->|branch-per-task| TaskBranches["task/{uuid}/"]
    
    subgraph task["Task Branch Structure"]
        TaskJSON["task.json<br/>metadata + status"]
        PromptMD["prompt.md<br/>input"]
        ResponseMD["response.md<br/>LLM output"]
    end
```

## Quick Start

### Prerequisites
- Bun (for frontend/dashboard)
- Rust (for orchestrator)
- Git

### Setup

1. **Clone and configure:**
```bash
git clone https://github.com/hisgarden/GrandCentral.git
cd GrandCentral

# Initialize state repository
mkdir -p gc-state
cd gc-state
git init
cd ..

# Configure providers (only Ollama required for minimal setup)
echo 'OLLAMA_BASE_URL="http://localhost:11434"' > .env
echo 'OLLAMA_MODEL="qwen2.5-coder:14b"' >> .env
```

2. **Start the backend:**
```bash
cd orchestrator
cargo run
# Server starts on http://localhost:8080
```

3. **Start the frontend:**
```bash
cd ..
bun install
bun run dev
# Dashboard available at http://localhost:3000
```

4. **Submit your first task:**
```bash
curl -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d '{
    "prompt": "Write a hello world function in TypeScript",
    "provider": "ollama"
  }'
```

## How It Works

### Core Components

1. **Orchestrator** (`orchestrator/`): Rust backend that manages all task flow
2. **Dashboard** (`dashboard/`): Bun+Hono web interface for monitoring
3. **State Repository** (`gc-state/`): Git repository storing all tasks
4. **CLI Tools** (`scripts/`): Command-line utilities for interacting with the system

### Task Lifecycle

1. **Task Creation**: API receives a prompt + optional provider preference
2. **Branch Creation**: Creates `task/{uuid}` branch in state repository
3. **Worker Assignment**: One of 2 workers picks up the task
4. **Provider Selection**: Cost-based router chooses optimal LLM provider
5. **Execution**: LLM processes the prompt, result stored in `response.md`
6. **Completion**: Task status updated, branch archived

### Git-Centric Design

```bash
gc-state/
├── main                    # Main branch tracking completed tasks
└── task/{uuid}/            # Per-task branch structure
    ├── task.json           # Metadata: status, provider, cost, timestamps
    ├── prompt.md           # Original user input
    └── response.md         # LLM-generated output
```

This structure means:
- Every task is a Git branch
- Every status update is a Git commit
- Crash recovery = `git checkout task/{uuid}`
- Task history = `git log task/{uuid}`

## Key Features

### Cost-Based Routing
GrandCentral automatically selects the most cost-effective provider:
- **Ollama** (local, free): First choice if healthy
- **DeepInfra** (cloud, cheap): Backs up Ollama
- **Claude/OpenAI** (cloud, premium): Fallback for complex tasks

### Built-in Observability
- Real-time dashboard showing task queue, costs, and provider health
- Git commit history as audit trail
- Structured logging with JSON output

### Local-First Philosophy
- Runs entirely on localhost
- No external dependencies beyond LLM providers
- State stored in plain Git repository
- Fast development loop

## Provider Configuration

Available providers (configure via `.env`):

| Provider | Cost | Use Case |
|----------|------|----------|
| **Ollama** | Free | Local development, simple tasks |
| **DeepInfra** | ~$0.10/M token | Cost-effective cloud inference |
| **Claude** | Premium | High-quality, complex reasoning |

## API Reference

### `POST /tasks`
Create a new task.

```json
{
  "prompt": "Your task description here",
  "provider": "ollama"  // optional, defaults to auto-select
}
```

Response:
```json
{
  "task_id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "queued",
  "estimated_cost": 0.0
}
```

### `GET /tasks/{task_id}`
Get task status and result.

### `GET /tasks`
List all tasks with filtering options.

## CLI Usage

```bash
# Submit task
node scripts/cli.ts submit "Write a test suite"

# Check status
node scripts/cli.ts status <task_id>

# Stream output (if supported by provider)
node scripts/cli.ts stream <task_id>
```

## Development

### Tech Stack
- **Backend**: Rust (Axum, Tokio) - Fast, reliable orchestrator
- **Frontend**: Bun + Hono + HTMX - Lightweight reactive UI
- **Providers**: Ollama, DeepInfra, Claude APIs
- **State**: Git repository as database

### Running Tests
```bash
# Backend tests
cd orchestrator
cargo test

# Frontend tests
cd dashboard
bun test

# Integration tests
./scripts/test-integration.sh
```

## Design Philosophy

GrandCentral embodies practical, sustainable LLM task management:

1. **Local-first**: No cloud lock-in, runs anywhere
2. **Git-centric**: Familiar tools, robust state management
3. **Cost-aware**: Optimizes for real-world budgets
4. **Simple**: Few moving parts, easy to understand
5. **Extensible**: Add new providers via clean interfaces

## Roadmap

- [x] Basic Ollama integration
- [x] Git state management
- [x] Cost-based routing
- [x] Web dashboard
- [ ] Batch task processing
- [ ] Provider plugins system
- [ ] Task dependencies/chaining
- [ ] Advanced scheduling
- [ ] Advanced cost optimization

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## License

MIT - See [LICENSE](LICENSE) file