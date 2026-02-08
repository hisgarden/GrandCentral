# Design: GrandCentral and Gas Town

GrandCentral is inspired by Steve Yegge's [Gas Town](https://github.com/steveyegge/gastown). Both projects use Git as a database and branches as work units. That's roughly where the similarities end.

## The Metaphor

**Gas Town is a boomtown. GrandCentral is a train station.**

Gas Town is a sprawling frontier settlement -- 20-30 agents swarming in parallel, a Mayor coordinating, Polecats doing grunt work, a Refinery processing merges, a Witness supervising, Dogs on cleanup patrol. It runs on tmux sessions and Claude Code instances, burning through API calls to keep the engines turning. The architecture is industrial: extract value by throwing agents at problems.

GrandCentral is a dispatcher's booth. One person, a switchboard, three tracks. A task arrives, the dispatcher checks which line is open -- the local (Ollama, free), the regional (DeepInfra, cheap), or the express (Claude, premium) -- and sends it on its way. Every departure and arrival is logged in the ledger. It's quiet. It's deliberate. It costs almost nothing to run.

## Side by Side

| | Gas Town | GrandCentral |
|---|---|---|
| **Metaphor** | Boomtown / refinery | Train station / dispatch |
| **Language** | Go (CLI + tmux orchestration) | Rust (Axum HTTP server) |
| **Scale** | 20-30 parallel Claude Code agents | 2 workers polling a queue |
| **Agent roles** | 7 specialized (Mayor, Polecat, Witness, Refinery, Crew, Deacon, Dog) | Homogeneous worker pool |
| **State model** | Git + Beads (structured JSONL ledger) + SQLite convoys | Git branches (one per task, plain files) |
| **Work units** | Beads (issue-like, with formulas and convoys) | Tasks (prompt in, response out) |
| **Cost posture** | Burn now, optimize later | Minimize from day one |
| **Provider strategy** | Claude Code only | 3-tier fallback: free, cheap, premium |
| **Design approach** | Vibecoded, emergent, 200+ files | SOLID + TDD, 3 crates, 14 tests |
| **Task model** | Continuous streams with dependencies | Discrete one-shot tasks |
| **Conflict resolution** | Refinery agent resolves merge conflicts | Simple merge-to-main archival |
| **Interface** | tmux + CLI (`gt`) | REST API + web dashboard + CLI |

## What They Share

Both projects reject databases in favor of Git:

- **Branch-per-task** -- each work unit lives on its own branch, isolated from the rest.
- **Commits as state transitions** -- every status change is a commit, giving full audit history.
- **Persistence through restarts** -- tasks survive crashes because they're in Git, not memory.
- **Local-first** -- both can run entirely on your machine.

These aren't incidental similarities. Gas Town proved that Git-as-database works for agent orchestration. GrandCentral took that lesson and built on it.

## Where They Diverge

Gas Town answers: *What happens when you have unlimited agents and money?*

GrandCentral answers: *What happens when you have taste and constraints?*

**Complexity.** Gas Town has Beads with formulas, Convoys with SQLite-backed queries, Molecules (autonomous behaviors), a mail protocol between agents, escalation systems, federation across workspaces. It's a small operating system. GrandCentral has tasks, providers, and a router. That's it.

**Cost.** Gas Town uses Claude Code exclusively -- premium-tier API calls at scale across dozens of agents. GrandCentral checks Ollama first because it's free. DeepInfra second because it's cheap. Claude last because it's expensive. The router does a health check at each tier and picks the cheapest one that's alive.

**Design philosophy.** Gas Town was vibecoded into existence -- built fast, iterated on in real time, shaped by the agents themselves. GrandCentral was designed with SOLID principles, test-driven development, and Rust's type system catching bugs at compile time.

**Scaling strategy.** Gas Town scales horizontally: more agents, more roles, more specialized behaviors. GrandCentral scales vertically: smarter routing, better models on the same simple architecture.

## The Gentle Version

If Gas Town is a gold rush camp -- prospectors everywhere, dynamite going off, fortunes made and lost daily -- then GrandCentral is the post office in the next town over. Letters come in, get sorted by urgency, and go out on the next available carrier. No drama. No waste. Everything accounted for.

Both towns need each other. Gas Town proves what's possible. GrandCentral proves what's sustainable.
