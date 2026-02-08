#!/usr/bin/env bun
import { parseArgs } from "util";

const ORCHESTRATOR_URL = Bun.env.ORCHESTRATOR_URL || "http://localhost:8080";

interface TaskRequest {
  description: string;
  prompt: string;
  provider?: string;
  model?: string;
}

async function createTask(task: TaskRequest) {
  const response = await fetch(`${ORCHESTRATOR_URL}/tasks`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(task),
  });

  if (!response.ok) {
    const err = await response.json();
    throw new Error(`Failed to create task: ${err.error}`);
  }

  const result = await response.json();
  console.log("Task created:");
  console.log(`  ID:     ${result.id}`);
  console.log(`  Branch: ${result.branch}`);
  console.log(`  Status: ${result.status}`);
  return result;
}

async function getTask(taskId: string) {
  const response = await fetch(`${ORCHESTRATOR_URL}/tasks/${taskId}`);
  if (!response.ok) {
    throw new Error(`Task not found: ${taskId}`);
  }
  const result = await response.json();
  console.log(`Task ${result.id}:`);
  console.log(`  Description: ${result.description}`);
  console.log(`  Provider:    ${result.provider}`);
  console.log(`  Model:       ${result.model || "default"}`);
  console.log(`  Status:      ${result.status}`);
  if (result.response) {
    console.log(`  Response:\n${result.response}`);
  }
  return result;
}

async function listTasks(status?: string) {
  const url = status
    ? `${ORCHESTRATOR_URL}/tasks?status=${status}`
    : `${ORCHESTRATOR_URL}/tasks`;
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error("Failed to list tasks");
  }
  const tasks = await response.json();
  if (tasks.length === 0) {
    console.log("No tasks found.");
    return;
  }
  console.log(
    `${"ID".padEnd(38)} ${"STATUS".padEnd(12)} ${"PROVIDER".padEnd(12)} DESCRIPTION`,
  );
  console.log("-".repeat(90));
  for (const t of tasks) {
    console.log(
      `${t.id.padEnd(38)} ${t.status.padEnd(12)} ${t.provider.padEnd(12)} ${t.description}`,
    );
  }
}

async function listProviders() {
  const response = await fetch(`${ORCHESTRATOR_URL}/providers`);
  if (!response.ok) {
    throw new Error("Failed to list providers");
  }
  const providers = await response.json();
  console.log(
    `${"NAME".padEnd(12)} ${"MODEL".padEnd(40)} ${"COST".padEnd(8)} HEALTHY`,
  );
  console.log("-".repeat(70));
  for (const p of providers) {
    console.log(
      `${p.name.padEnd(12)} ${p.default_model.padEnd(40)} ${p.cost_tier.padEnd(8)} ${p.healthy ? "yes" : "no"}`,
    );
  }
}

async function listWorkers() {
  const response = await fetch(`${ORCHESTRATOR_URL}/workers`);
  if (!response.ok) {
    throw new Error("Failed to get workers");
  }
  const result = await response.json();
  console.log(`Workers: ${result.count} (${result.status})`);
}

async function main() {
  const { values, positionals } = parseArgs({
    args: Bun.argv.slice(2),
    options: {
      provider: { type: "string", short: "p" },
      model: { type: "string", short: "m" },
      description: { type: "string", short: "d" },
      prompt: { type: "string" },
      task: { type: "string", short: "t" },
      status: { type: "string", short: "s" },
    },
    allowPositionals: true,
  });

  const command = positionals[0];

  switch (command) {
    case "create":
      if (!values.description || !values.prompt) {
        console.error(
          'Usage: bun run cli create -d "description" --prompt "your prompt" [-p provider] [-m model]',
        );
        process.exit(1);
      }
      await createTask({
        description: values.description,
        prompt: values.prompt,
        provider: values.provider,
        model: values.model,
      });
      break;

    case "get":
      if (!values.task) {
        console.error("Usage: bun run cli get -t <task-id>");
        process.exit(1);
      }
      await getTask(values.task);
      break;

    case "list":
      await listTasks(values.status);
      break;

    case "providers":
      await listProviders();
      break;

    case "workers":
      await listWorkers();
      break;

    default:
      console.log(`
GrandCentral CLI

Usage:
  bun run cli create -d "description" --prompt "prompt text" [-p provider] [-m model]
  bun run cli get -t <task-id>
  bun run cli list [-s status]
  bun run cli providers
  bun run cli workers

Examples:
  bun run cli create -d "Add tests" --prompt "Write unit tests for auth.rs" -p ollama
  bun run cli create -d "Explain code" --prompt "Explain this module" -p deepinfra -m deepseek-ai/DeepSeek-V3.2
  bun run cli create -d "Refactor" --prompt "Refactor to SOLID" -p claude -m claude-opus-4-6
  bun run cli list -s completed
  bun run cli get -t 550e8400-e29b-41d4-a716-446655440000
`);
  }
}

main().catch((error) => {
  console.error(`Error: ${error.message}`);
  process.exit(1);
});
