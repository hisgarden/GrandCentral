use std::sync::{Arc, Mutex};
use std::time::Duration;

use gitstate::task::TaskStatus;
use gitstate::GitStateManager;
use providers::CompletionOptions;
use tracing::{error, info, warn};

use crate::router::CostRouter;

/// Worker pool that polls for queued tasks and dispatches them to providers.
pub struct WorkerPool {
    state: Arc<Mutex<GitStateManager>>,
    router: Arc<CostRouter>,
    worker_count: usize,
}

impl WorkerPool {
    pub fn new(
        state: Arc<Mutex<GitStateManager>>,
        router: Arc<CostRouter>,
        worker_count: usize,
    ) -> Self {
        Self {
            state,
            router,
            worker_count,
        }
    }

    /// Spawn worker tasks. Each worker polls for queued tasks.
    pub fn start(&self) {
        for i in 0..self.worker_count {
            let state = self.state.clone();
            let router = self.router.clone();
            let worker_id = format!("worker-{}", i);

            tokio::spawn(async move {
                info!("{} started", worker_id);
                loop {
                    if let Err(e) = process_one_task(&worker_id, &state, &router).await {
                        error!("{} error: {}", worker_id, e);
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });
        }
        info!("Started {} workers", self.worker_count);
    }
}

async fn process_one_task(
    worker_id: &str,
    state: &Arc<Mutex<GitStateManager>>,
    router: &Arc<CostRouter>,
) -> anyhow::Result<()> {
    // Find a queued task (hold lock briefly)
    let task = {
        let mgr = state
            .lock()
            .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
        let queued = mgr.list_tasks(Some(TaskStatus::Queued))?;
        queued.into_iter().next()
    };

    let task = match task {
        Some(t) => t,
        None => return Ok(()), // Nothing to do
    };

    info!("{} picked up task {}", worker_id, task.id);

    // Mark as running (hold lock briefly)
    {
        let mgr = state
            .lock()
            .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
        mgr.update_status(&task.id, TaskStatus::Running)?;
    }

    // Read the prompt (hold lock briefly)
    let prompt = {
        let mgr = state
            .lock()
            .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
        mgr.get_prompt(&task.id)?
    };

    // Resolve provider (no lock needed)
    let provider_name = if task.provider.is_empty() || task.provider == "auto" {
        None
    } else {
        Some(task.provider.as_str())
    };

    let provider = match router.resolve(provider_name).await {
        Some(p) => p,
        None => {
            let msg = format!("No available provider for '{}'", task.provider);
            warn!("{}", msg);
            let mgr = state
                .lock()
                .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
            mgr.fail_task(&task.id, &msg)?;
            return Ok(());
        }
    };

    info!(
        "{} sending task {} to {} (model: {})",
        worker_id,
        task.id,
        provider.name(),
        task.model.as_deref().unwrap_or(provider.default_model())
    );

    // Call the provider (no lock held — this is the expensive async call)
    let options = CompletionOptions {
        model: task.model.clone(),
        max_tokens: None,
        temperature: None,
    };

    match provider.complete(&prompt, &options).await {
        Ok(response) => {
            let mgr = state
                .lock()
                .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
            mgr.write_response(&task.id, &response.content)?;
            info!(
                "{} completed task {} via {} ({})",
                worker_id, task.id, response.provider, response.model
            );
        }
        Err(e) => {
            let mgr = state
                .lock()
                .map_err(|e2| anyhow::anyhow!("Lock poisoned: {}", e2))?;
            mgr.fail_task(&task.id, &e.to_string())?;
            error!("{} task {} failed: {}", worker_id, task.id, e);
        }
    }

    Ok(())
}
