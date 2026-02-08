use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::{
    CompletionOptions, CompletionResponse, CostTier, Provider, ProviderConfig, TokenUsage,
};

const ANTHROPIC_VERSION: &str = "2023-06-01";

pub struct ClaudeProvider {
    base_url: String,
    default_model: String,
    api_key: String,
    client: reqwest::Client,
}

impl ClaudeProvider {
    /// Returns None if the API key env var is not set.
    pub fn new(config: &ProviderConfig) -> Option<Self> {
        let env_var = config.api_key_env.as_deref().unwrap_or("ANTHROPIC_API_KEY");
        let api_key = std::env::var(env_var).ok()?;

        Some(Self {
            base_url: config.base_url.trim_end_matches('/').to_string(),
            default_model: config.default_model.clone(),
            api_key,
            client: reqwest::Client::new(),
        })
    }
}

#[derive(Serialize)]
struct MessagesRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct MessagesResponse {
    content: Vec<ContentBlock>,
    model: String,
    usage: AnthropicUsage,
}

#[derive(Deserialize)]
struct ContentBlock {
    text: Option<String>,
}

#[derive(Deserialize)]
struct AnthropicUsage {
    input_tokens: u32,
    output_tokens: u32,
}

#[async_trait]
impl Provider for ClaudeProvider {
    async fn complete(
        &self,
        prompt: &str,
        options: &CompletionOptions,
    ) -> Result<CompletionResponse> {
        let model = options.model.as_deref().unwrap_or(&self.default_model);
        let max_tokens = options.max_tokens.unwrap_or(4096);

        let request = MessagesRequest {
            model: model.to_string(),
            max_tokens,
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
            temperature: options.temperature,
        };

        let response = self
            .client
            .post(format!("{}/messages", self.base_url))
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("content-type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to connect to Anthropic API")?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Anthropic API returned {}: {}", status, body);
        }

        let messages_resp: MessagesResponse = response
            .json()
            .await
            .context("Failed to parse Anthropic response")?;

        let content = messages_resp
            .content
            .into_iter()
            .filter_map(|block| block.text)
            .collect::<Vec<_>>()
            .join("");

        Ok(CompletionResponse {
            content,
            model: messages_resp.model,
            provider: "claude".to_string(),
            usage: Some(TokenUsage {
                prompt_tokens: messages_resp.usage.input_tokens,
                completion_tokens: messages_resp.usage.output_tokens,
            }),
        })
    }

    fn name(&self) -> &str {
        "claude"
    }

    fn default_model(&self) -> &str {
        &self.default_model
    }

    fn cost_tier(&self) -> CostTier {
        CostTier::Premium
    }

    async fn health_check(&self) -> bool {
        // Anthropic doesn't expose a health endpoint.
        // A lightweight check: verify the key format is present.
        !self.api_key.is_empty()
    }
}
