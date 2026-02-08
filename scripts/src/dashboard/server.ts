#!/usr/bin/env bun
import { Hono } from "hono";

const app = new Hono();
const ORCHESTRATOR_URL = Bun.env.ORCHESTRATOR_URL || "http://localhost:8080";

// API proxy routes
app.get("/api/health", async (c) => {
  try {
    const response = await fetch(`${ORCHESTRATOR_URL}/health`);
    return c.json(await response.json());
  } catch {
    return c.json({ status: "unreachable" }, 503);
  }
});

app.get("/api/tasks", async (c) => {
  try {
    const status = c.req.query("status");
    const url = status
      ? `${ORCHESTRATOR_URL}/tasks?status=${status}`
      : `${ORCHESTRATOR_URL}/tasks`;
    const response = await fetch(url);
    return c.json(await response.json());
  } catch (error: any) {
    return c.json({ error: error.message }, 500);
  }
});

app.get("/api/tasks/:id", async (c) => {
  const id = c.req.param("id");
  try {
    const response = await fetch(`${ORCHESTRATOR_URL}/tasks/${id}`);
    return c.json(await response.json());
  } catch (error: any) {
    return c.json({ error: error.message }, 500);
  }
});

app.post("/api/tasks", async (c) => {
  try {
    const body = await c.req.json();
    const response = await fetch(`${ORCHESTRATOR_URL}/tasks`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    return c.json(await response.json(), response.status as any);
  } catch (error: any) {
    return c.json({ error: error.message }, 500);
  }
});

app.get("/api/providers", async (c) => {
  try {
    const response = await fetch(`${ORCHESTRATOR_URL}/providers`);
    return c.json(await response.json());
  } catch (error: any) {
    return c.json({ error: error.message }, 500);
  }
});

app.get("/api/workers", async (c) => {
  try {
    const response = await fetch(`${ORCHESTRATOR_URL}/workers`);
    return c.json(await response.json());
  } catch (error: any) {
    return c.json({ error: error.message }, 500);
  }
});

// Dashboard HTML
app.get("/", (c) => c.html(DASHBOARD_HTML));

const DASHBOARD_HTML = `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>GrandCentral</title>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
      background: #0f1419; color: #e6edf3; padding: 20px;
    }
    .container { max-width: 1200px; margin: 0 auto; }
    header {
      background: linear-gradient(135deg, #1a1f2e, #161b26);
      padding: 24px 30px; border-radius: 12px; margin-bottom: 24px;
    }
    h1 { font-size: 2em; color: #58a6ff; margin-bottom: 4px; }
    .subtitle { color: #8b949e; }
    .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 16px; margin-bottom: 24px; }
    .card {
      background: #161b22; border: 1px solid #30363d;
      border-radius: 8px; padding: 20px;
    }
    .card h2 { color: #58a6ff; margin-bottom: 12px; font-size: 1.1em; }
    .metric { font-size: 2.2em; font-weight: 700; color: #58a6ff; }
    .metric-label { color: #8b949e; font-size: 0.85em; margin-top: 4px; }
    .status-badge {
      display: inline-block; padding: 3px 10px; border-radius: 10px;
      font-size: 0.8em; font-weight: 600;
    }
    .status-healthy, .status-completed { background: #238636; color: #fff; }
    .status-unhealthy, .status-failed { background: #da3633; color: #fff; }
    .status-queued { background: #8957e5; color: #fff; }
    .status-running { background: #0969da; color: #fff; }
    .status-cancelled { background: #6e7681; color: #fff; }
    button {
      background: #0969da; color: white; border: none;
      padding: 8px 16px; border-radius: 6px; cursor: pointer;
      font-weight: 600; transition: background 0.2s;
    }
    button:hover { background: #0550ae; }
    input, select, textarea {
      width: 100%; padding: 8px 10px; margin: 6px 0;
      background: #0d1117; border: 1px solid #30363d;
      border-radius: 6px; color: #e6edf3; font-size: 0.95em;
    }
    textarea { min-height: 80px; resize: vertical; }
    .task-item {
      background: #0d1117; padding: 12px; margin-bottom: 8px;
      border-radius: 6px; border-left: 3px solid #30363d;
    }
    .task-item.completed { border-left-color: #238636; }
    .task-item.running { border-left-color: #0969da; }
    .task-item.queued { border-left-color: #8957e5; }
    .task-item.failed { border-left-color: #da3633; }
    .task-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; }
    .task-id { font-family: monospace; color: #8b949e; font-size: 0.8em; }
    .task-meta { color: #8b949e; font-size: 0.8em; }
    .provider-row { display: flex; justify-content: space-between; padding: 6px 0; border-bottom: 1px solid #21262d; }
    .provider-row:last-child { border-bottom: none; }
  </style>
</head>
<body>
  <div class="container">
    <header>
      <h1>GrandCentral</h1>
      <p class="subtitle">Multi-agent orchestration &mdash; Git-native, cost-optimized</p>
    </header>

    <div class="grid">
      <div class="card">
        <h2>System</h2>
        <div id="system-status">Loading...</div>
      </div>
      <div class="card">
        <h2>Workers</h2>
        <div class="metric" id="worker-count">-</div>
        <div class="metric-label">active</div>
      </div>
      <div class="card">
        <h2>Tasks</h2>
        <div class="metric" id="task-count">-</div>
        <div class="metric-label">total</div>
      </div>
    </div>

    <div class="grid">
      <div class="card">
        <h2>Providers</h2>
        <div id="providers-list">Loading...</div>
      </div>
      <div class="card">
        <h2>Create Task</h2>
        <form id="task-form">
          <input type="text" id="task-desc" placeholder="Description" required />
          <textarea id="task-prompt" placeholder="Prompt" required></textarea>
          <select id="task-provider">
            <option value="">Auto (cheapest available)</option>
            <option value="ollama">Ollama</option>
            <option value="deepinfra">DeepInfra</option>
            <option value="claude">Claude</option>
          </select>
          <select id="task-model">
            <option value="">Default model</option>
          </select>
          <button type="submit">Create Task</button>
        </form>
      </div>
    </div>

    <div class="card">
      <h2>Recent Tasks</h2>
      <div id="tasks-list">Loading...</div>
    </div>
  </div>

  <script>
    const API = '';

    async function fetchHealth() {
      try {
        const r = await fetch(API + '/api/health');
        const d = await r.json();
        const ok = d.status === 'healthy';
        document.getElementById('system-status').innerHTML =
          '<span class="status-badge status-' + (ok ? 'healthy' : 'unhealthy') + '">'
          + d.status.toUpperCase() + '</span>'
          + (d.version ? ' <span style="color:#8b949e;font-size:0.85em">v' + d.version + '</span>' : '');
      } catch {
        document.getElementById('system-status').innerHTML =
          '<span class="status-badge status-unhealthy">UNREACHABLE</span>';
      }
    }

    async function fetchWorkers() {
      try {
        const r = await fetch(API + '/api/workers');
        const d = await r.json();
        document.getElementById('worker-count').textContent = d.count || 0;
      } catch { document.getElementById('worker-count').textContent = '?'; }
    }

    async function fetchProviders() {
      try {
        const r = await fetch(API + '/api/providers');
        const providers = await r.json();
        document.getElementById('providers-list').innerHTML = providers.map(p =>
          '<div class="provider-row">' +
          '<span>' + p.name + ' <span style="color:#8b949e;font-size:0.8em">(' + p.cost_tier + ')</span></span>' +
          '<span class="status-badge status-' + (p.healthy ? 'healthy' : 'unhealthy') + '">' +
          (p.healthy ? 'UP' : 'DOWN') + '</span></div>'
        ).join('') || 'No providers configured';
      } catch { document.getElementById('providers-list').innerHTML = 'Failed to load'; }
    }

    async function fetchTasks() {
      try {
        const r = await fetch(API + '/api/tasks');
        const tasks = await r.json();
        document.getElementById('task-count').textContent = tasks.length || 0;
        document.getElementById('tasks-list').innerHTML = tasks.slice(0, 20).map(t =>
          '<div class="task-item ' + t.status + '">' +
          '<div class="task-header">' +
          '<span class="task-id">' + t.id + '</span>' +
          '<span class="status-badge status-' + t.status + '">' + t.status + '</span></div>' +
          '<div>' + t.description + '</div>' +
          '<div class="task-meta">' + t.provider + (t.model ? ' / ' + t.model : '') + '</div></div>'
        ).join('') || 'No tasks yet';
      } catch { document.getElementById('tasks-list').innerHTML = 'Failed to load'; }
    }

    const modelsByProvider = {
      ollama: [
        { value: 'qwen2.5-coder:14b', label: 'Qwen 2.5 Coder 14B' },
      ],
      deepinfra: [
        { value: 'deepseek-ai/DeepSeek-V3.2', label: 'DeepSeek V3.2' },
        { value: 'Qwen/Qwen3-Coder-480B-A35B-Instruct-Turbo', label: 'Qwen3 Coder 480B' },
        { value: 'nvidia/Nemotron-3-Nano-30B-A3B', label: 'Nemotron 3 Nano 30B' },
        { value: 'zai-org/GLM-4.7-Flash', label: 'GLM 4.7 Flash' },
        { value: 'Qwen/Qwen3-235B-A22B-Instruct-2507', label: 'Qwen 3 235B' },
      ],
      claude: [
        { value: 'claude-sonnet-4-5-20250929', label: 'Claude Sonnet 4.5' },
        { value: 'claude-haiku-4-5-20251001', label: 'Claude Haiku 4.5' },
        { value: 'claude-opus-4-6', label: 'Claude Opus 4.6' },
      ],
    };

    document.getElementById('task-provider').addEventListener('change', (e) => {
      const provider = e.target.value;
      const modelSelect = document.getElementById('task-model');
      modelSelect.innerHTML = '<option value="">Default model</option>';
      if (provider && modelsByProvider[provider]) {
        modelsByProvider[provider].forEach(m => {
          modelSelect.innerHTML += '<option value="' + m.value + '">' + m.label + '</option>';
        });
      }
    });

    document.getElementById('task-form').addEventListener('submit', async (e) => {
      e.preventDefault();
      const body = {
        description: document.getElementById('task-desc').value,
        prompt: document.getElementById('task-prompt').value,
        provider: document.getElementById('task-provider').value || undefined,
        model: document.getElementById('task-model').value || undefined,
      };
      try {
        const r = await fetch(API + '/api/tasks', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(body),
        });
        if (r.ok) {
          document.getElementById('task-form').reset();
          fetchTasks();
        } else {
          const err = await r.json();
          alert('Error: ' + (err.error || 'Unknown'));
        }
      } catch (err) { alert('Error: ' + err.message); }
    });

    fetchHealth(); fetchWorkers(); fetchProviders(); fetchTasks();
    setInterval(() => { fetchHealth(); fetchWorkers(); fetchProviders(); fetchTasks(); }, 5000);
  </script>
</body>
</html>`;

const port = parseInt(Bun.env.PORT || "3000");
console.log(`GrandCentral Dashboard: http://localhost:${port}`);
console.log(`Proxying to orchestrator at ${ORCHESTRATOR_URL}`);

export default { port, fetch: app.fetch };
