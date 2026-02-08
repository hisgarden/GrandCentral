pub mod claude;
pub mod ollama;
pub mod openai;

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Cost tier for routing decisions. Cheapest available provider wins by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CostTier {
    Free,
    Cheap,
    Premium,
}

/// Options for a completion request.
#[derive(Debug, Clone, Default)]
pub struct CompletionOptions {
    pub model: Option<String>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

/// Response from a completion request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionResponse {
    pub content: String,
    pub model: String,
    pub provider: String,
    pub usage: Option<TokenUsage>,
}

/// Token usage for cost tracking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
}

/// The core provider abstraction. All LLM providers implement this trait.
#[async_trait]
pub trait Provider: Send + Sync {
    /// Send a prompt and get a completion response.
    async fn complete(
        &self,
        prompt: &str,
        options: &CompletionOptions,
    ) -> Result<CompletionResponse>;

    /// Provider name (e.g., "ollama", "deepinfra", "claude").
    fn name(&self) -> &str;

    /// Default model for this provider.
    fn default_model(&self) -> &str;

    /// Cost tier for routing decisions.
    fn cost_tier(&self) -> CostTier;

    /// Check if the provider is reachable.
    async fn health_check(&self) -> bool;
}

/// Provider configuration loaded from providers.toml.
#[derive(Debug, Clone, Deserialize)]
pub struct ProviderConfig {
    pub enabled: bool,
    pub base_url: String,
    pub default_model: String,
    pub cost_tier: CostTier,
    #[serde(default)]
    pub api_key_env: Option<String>,
}

/// Build all enabled providers from config.
/// Any key whose config uses OpenAI-compatible chat/completions API is routed
/// through `OpenAiProvider`; only "ollama" and "claude" have dedicated impls.
pub fn build_providers(
    configs: &std::collections::HashMap<String, ProviderConfig>,
) -> Vec<Box<dyn Provider>> {
    let mut providers: Vec<Box<dyn Provider>> = Vec::new();

    for (name, cfg) in configs {
        if !cfg.enabled {
            continue;
        }
        match name.as_str() {
            "ollama" => {
                providers.push(Box::new(ollama::OllamaProvider::new(cfg)));
            }
            "claude" => {
                if let Some(provider) = claude::ClaudeProvider::new(cfg) {
                    providers.push(Box::new(provider));
                }
            }
            // Everything else is treated as OpenAI-compatible
            _ => {
                if let Some(provider) = openai::OpenAiProvider::new(cfg, name) {
                    providers.push(Box::new(provider));
                }
            }
        }
    }

    // Sort by cost tier (cheapest first) for default routing
    providers.sort_by_key(|p| p.cost_tier());
    providers
}
