#!/usr/bin/env bun

const API = Bun.env.ORCHESTRATOR_URL || "http://localhost:8080";
const POLL_INTERVAL = 2000;
const POLL_TIMEOUT = 60000;

let passed = 0;
let failed = 0;
let skipped = 0;

function pass(name: string, detail?: string) {
  passed++;
  console.log(`  \x1b[32m[PASS]\x1b[0m ${name}${detail ? ` -- ${detail}` : ""}`);
}

function fail(name: string, detail?: string) {
  failed++;
  console.log(`  \x1b[31m[FAIL]\x1b[0m ${name}${detail ? ` -- ${detail}` : ""}`);
}

function skip(name: string, reason?: string) {
  skipped++;
  console.log(`  \x1b[33m[SKIP]\x1b[0m ${name}${reason ? ` -- ${reason}` : ""}`);
}

async function pollTask(taskId: string, timeoutMs: number): Promise<any> {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    const r = await fetch(`${API}/tasks/${taskId}`);
    if (r.ok) {
      const task = await r.json();
      if (task.status === "completed" || task.status === "failed") {
        return { ...task, elapsed: ((Date.now() - start) / 1000).toFixed(1) };
      }
    }
    await Bun.sleep(POLL_INTERVAL);
  }
  return { status: "timeout", elapsed: ((Date.now() - start) / 1000).toFixed(1) };
}

async function testHealth(): Promise<boolean> {
  try {
    const r = await fetch(`${API}/health`);
    const d = await r.json();
    if (d.status === "healthy") {
      pass("Health check", `v${d.version}`);
      return true;
    }
    fail("Health check", `status: ${d.status}`);
    return false;
  } catch (e: any) {
    fail("Health check", `orchestrator unreachable at ${API}`);
    return false;
  }
}

async function testProviders(): Promise<Record<string, boolean>> {
  const healthy: Record<string, boolean> = {};
  try {
    const r = await fetch(`${API}/providers`);
    const providers = await r.json();
    const healthyCount = providers.filter((p: any) => p.healthy).length;
    if (healthyCount > 0) {
      pass("Providers available", `${healthyCount} healthy`);
    } else {
      fail("Providers available", "none healthy");
    }
    for (const p of providers) {
      healthy[p.name] = p.healthy;
    }
  } catch {
    fail("Providers available", "could not fetch");
  }
  return healthy;
}

async function testTask(
  name: string,
  provider: string | undefined,
  prompt: string,
  expectInResponse?: string,
  healthyProviders?: Record<string, boolean>,
) {
  if (provider && healthyProviders && !healthyProviders[provider]) {
    skip(name, `${provider} not healthy`);
    return;
  }

  try {
    const body: any = { description: name, prompt };
    if (provider) body.provider = provider;

    const r = await fetch(`${API}/tasks`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });

    if (!r.ok) {
      const err = await r.json();
      fail(name, err.error || r.statusText);
      return;
    }

    const created = await r.json();
    const result = await pollTask(created.id, POLL_TIMEOUT);

    if (result.status === "completed") {
      if (expectInResponse) {
        const response = result.response || "";
        if (response.toLowerCase().includes(expectInResponse.toLowerCase())) {
          pass(name, `completed (${result.elapsed}s)`);
        } else {
          fail(name, `completed but response missing "${expectInResponse}"`);
        }
      } else {
        if (result.response && result.response.length > 0) {
          pass(name, `completed (${result.elapsed}s)`);
        } else {
          fail(name, "completed but empty response");
        }
      }
    } else if (result.status === "failed") {
      fail(name, `failed -- ${result.error || "unknown error"}`);
    } else {
      fail(name, `timeout after ${result.elapsed}s`);
    }
  } catch (e: any) {
    fail(name, e.message);
  }
}

async function main() {
  console.log("\nGrandCentral Smoke Test\n");

  const reachable = await testHealth();
  if (!reachable) {
    console.log("\n  Orchestrator not running. Start it with: cargo run\n");
    process.exit(1);
  }

  const healthy = await testProviders();

  console.log("");

  await testTask(
    'Ollama: "What is 2+2?"',
    "ollama",
    "What is 2+2? Reply with just the number.",
    "4",
    healthy,
  );

  await testTask(
    'DeepInfra: "What is 3+3?"',
    "deepinfra",
    "What is 3+3? Reply with just the number.",
    "6",
    healthy,
  );

  await testTask(
    'Auto-route: "Say hello"',
    undefined,
    "Say hello in one sentence.",
    undefined,
    healthy,
  );

  console.log(
    `\n  Results: \x1b[32m${passed} passed\x1b[0m, \x1b[31m${failed} failed\x1b[0m, \x1b[33m${skipped} skipped\x1b[0m\n`,
  );

  process.exit(failed > 0 ? 1 : 0);
}

main();
