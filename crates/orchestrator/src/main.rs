mod api;
mod router;
mod worker;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::routing::{get, post};
use axum::Router;
use clap::Parser;
use gitstate::GitStateManager;
use providers::ProviderConfig;
use tower_http::cors::CorsLayer;
use tracing::info;
use tracing_subscriber::EnvFilter;

use api::AppState;
use router::CostRouter;
use worker::WorkerPool;

#[derive(Parser)]
#[command(name = "grandcentral", about = "Multi-agent orchestration system")]
struct Cli {
    /// Port to listen on
    #[arg(short, long, default_value = "8080")]
    port: u16,

    /// Path to the Git repository used for state
    #[arg(short, long, default_value = "./gc-state")]
    repo: PathBuf,

    /// Path to providers.toml config
    #[arg(short, long, default_value = "./config/providers.toml")]
    config: PathBuf,

    /// Number of worker threads
    #[arg(short, long, default_value = "2")]
    workers: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    // Initialize or open Git state repo
    let git = if cli.repo.exists() {
        info!("Opening existing state repo at {:?}", cli.repo);
        GitStateManager::open(&cli.repo)?
    } else {
        info!("Initializing new state repo at {:?}", cli.repo);
        GitStateManager::init(&cli.repo)?
    };
    let git = Arc::new(Mutex::new(git));

    // Load provider config
    let configs = load_provider_configs(&cli.config)?;
    let providers = providers::build_providers(&configs);

    if providers.is_empty() {
        tracing::warn!("No providers configured. Tasks will fail until providers are available.");
    } else {
        info!("Loaded {} provider(s)", providers.len());
    }

    let router = Arc::new(CostRouter::new(providers));

    // Start worker pool
    let pool = WorkerPool::new(git.clone(), router.clone(), cli.workers);
    pool.start();

    // Build Axum app
    let state = Arc::new(AppState {
        git,
        router,
        worker_count: cli.workers,
    });

    let app = Router::new()
        .route("/health", get(api::health))
        .route("/tasks", post(api::create_task).get(api::list_tasks))
        .route("/tasks/:id", get(api::get_task))
        .route("/tasks/:id/cancel", post(api::cancel_task))
        .route("/providers", get(api::list_providers))
        .route("/workers", get(api::workers))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], cli.port));
    info!("GrandCentral listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn load_provider_configs(path: &PathBuf) -> anyhow::Result<HashMap<String, ProviderConfig>> {
    if !path.exists() {
        tracing::warn!("Config file {:?} not found, using defaults", path);
        return Ok(default_configs());
    }

    let content = std::fs::read_to_string(path)?;
    let configs: HashMap<String, ProviderConfig> = toml::from_str(&content)?;
    Ok(configs)
}

fn default_configs() -> HashMap<String, ProviderConfig> {
    let mut map = HashMap::new();

    map.insert(
        "ollama".to_string(),
        ProviderConfig {
            enabled: true,
            base_url: "http://localhost:11434".to_string(),
            default_model: "qwen2.5-coder:14b".to_string(),
            cost_tier: providers::CostTier::Free,
            api_key_env: None,
        },
    );

    map.insert(
        "deepinfra".to_string(),
        ProviderConfig {
            enabled: true,
            base_url: "https://api.deepinfra.com/v1/openai".to_string(),
            default_model: "deepseek-ai/DeepSeek-V3.2".to_string(),
            cost_tier: providers::CostTier::Cheap,
            api_key_env: Some("OPENAI_API_KEY".to_string()),
        },
    );

    map.insert(
        "claude".to_string(),
        ProviderConfig {
            enabled: true,
            base_url: "https://api.anthropic.com/v1".to_string(),
            default_model: "claude-sonnet-4-5-20250929".to_string(),
            cost_tier: providers::CostTier::Premium,
            api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
        },
    );

    map
}
