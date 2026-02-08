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

## The Gut of Gas Town: Core Philosophy and Economics

To truly understand the difference between Gas Town and GrandCentral, we need to look at their core philosophical underpinnings—what each system fundamentally believes about development at scale.

### Gas Town: Unlimited Horizons, Factory Economics

Gas Town operates on Yegge's famous principle: "You won't like Gas Town if you ever have to think, even for a moment, about where money comes from." This isn't just about cost—it's about removing constraints to explore what's possible when implementation is essentially free. Gas Town embodies:

1. **Parallelism as Structural Primitive**: 25-30 Claude Code agents running simultaneously isn't an optimization—it's the baseline. Most multi-agent systems treat concurrency as a feature; Gas Town treats it as the starting condition.

2. **Git as Distributed Database**: Gas Town proves Git can be a complete persistence layer for multi-agent systems:
   - Beads = atomic work units stored as JSONL in Git
   - Every agent interaction = Git commit
   - Crash recovery = reading from Git and "seancing" (asking previous agent instances for context)
   - This eliminates traditional databases, queues, and external state management entirely

3. **Persistent Identities, Ephemeral Sessions**: Agents have persistent roles (Mayor, Witness, Refinery, etc.) but ephemeral sessions. Killing a tmux session doesn't kill the work; the next agent instance picks up where the last left off by reading from Git.

4. **The 7-Agent Hierarchy as Emergent Pattern**: Each role solves specific problems that only appear at scale:
   - **Mayor**: Human interface/coordinator (never writes code)
   - **Polecats**: Grunt workers (disposable cattle)
   - **Witness**: Solver of stuck Polecats
   - **Refinery**: Merge queue manager and conflict resolver  
   - **Crew**: Persistent agents for deep thinking
   - **Deacon**: System health daemon
   - **Dogs**: Maintenance agents under Deacon

5. **Vibecoding as Methodology**: Yegge claims: "It is 100% vibecoded. I've never seen the code." This isn't laziness—it's a deliberate position about where human attention should go at scale. With 25 agents writing code, you can't review every line; you shift to architectural oversight and quality gates.

6. **Conflict as Feature, Not Bug**: Gas Town explicitly expects and handles merge conflicts at scale. The Refinery agent doesn't just merge; it understands code, can reimplement solutions, and manages dependency chains. This acknowledges that with 20+ parallel agents, conflict resolution isn't a one-time operation—it's continuous.

7. **Factory Economics**: Gas Town operates on industrial principles:
   - Capital investment (Claude Code subscriptions)
   - Throughput optimization (more agents = faster)
   - Quality control gates (Witness, Refinery)
   - Maintenance costs (Deacon, Dogs)
   - Scaling strategy (horizontal = more agents)

8. **The Design-as-Bottleneck Revelation**: Gas Town's central insight: implementation is cheap, design is expensive. When agents write code instantly, the constraint moves upstream to:
   - Architectural decision-making
   - Product requirements
   - Interface design  
   - Coordination across parallel streams
   - Quality standard setting

### GrandCentral: Constrained Optimization, Sustainable Infrastructure

GrandCentral makes different tradeoffs from the ground up:

1. **Cost Consciousness as Foundational**: Instead of dismissing costs, GrandCentral embraces them as design constraints. Cost-based routing isn't an optimization—it's core to the architecture.

2. **Developer Focus**: Where Gas Town assumes you'll have 25 agents and barely look at the code, GrandCentral assumes you'll have 2 agents and want to review everything.

3. **Sustainability Over Scale**: GrandCentral doesn't ask "how big can we get?" but rather "how long can we maintain this?"

4. **Git-as-State Without Git-as-Everything**: GrandCentral keeps Git for task state but doesn't try to make it the entire persistence layer. State is intentional, not incidental.

5. **SOLID Over Vibecoding**: GrandCentral embraces traditional software engineering principles because they work at smaller scales with more human oversight.

### Philosophical Comparison Table

| Aspect | Gas Town | GrandCentral |
|--------|----------|--------------|
| **Economics** | Unlimited resources, explore possibilities | Constrained resources, optimize efficiency |
| **Scale** | Massive parallelism (25-30 agents) | Practical parallelism (1-5 agents) |
| **Git Role** | Complete persistence layer | Task state and coordination layer |
| **Code Review** | Architectural oversight only | Full code review expected |
| **Conflict Resolution** | Specialized agent (Refinery) with deep understanding | Simple merge-to-main with manual resolution |
| **Development Model** | Factory operation | Developer workflow enhancement |
| **Error Handling** | Crash recovery via state | Crash recovery with active monitoring |
| **Workflow Complexity** | Molecules, formulas, protocols | Simple tasks with clear boundaries |
| **Cost Consideration** | Explicitly ignored | Explicitly managed |
| **Learning Curve** | Massive (understand 7 agent types) | Moderate (understand 2 agent types) |

This philosophical difference explains why the metaphors diverge: Gas Town is the boomtown that emerged when gold was struck and money flowed freely; GrandCentral is the train station built during calmer times for sustainable long-term growth.

Where They Diverge

Gas Town answers: *What happens when you have unlimited agents and money?*

GrandCentral answers: *What happens when you have taste and constraints?*

**Complexity.** Gas Town has Beads with formulas, Convoys with SQLite-backed queries, Molecules (autonomous behaviors), a mail protocol between agents, escalation systems, federation across workspaces. It's a small operating system. GrandCentral has tasks, providers, and a router. That's it.

**Cost.** Gas Town uses Claude Code exclusively -- premium-tier API calls at scale across dozens of agents. GrandCentral checks Ollama first because it's free. DeepInfra second because it's cheap. Claude last because it's expensive. The router does a health check at each tier and picks the cheapest one that's alive.

**Design philosophy.** Gas Town was vibecoded into existence -- built fast, iterated on in real time, shaped by the agents themselves. GrandCentral was designed with SOLID principles, test-driven development, and Rust's type system catching bugs at compile time.

**Scaling strategy.** Gas Town scales horizontally: more agents, more roles, more specialized behaviors. GrandCentral scales vertically: smarter routing, better models on the same simple architecture.

## The Gentle Version

If Gas Town is a gold rush camp -- prospectors everywhere, dynamite going off, fortunes made and lost daily -- then GrandCentral is the post office in the next town over. Letters come in, get sorted by urgency, and go out on the next available carrier. No drama. No waste. Everything accounted for.

Both towns need each other. Gas Town proves what's possible. GrandCentral proves what's sustainable.
