use providers::{CostTier, Provider};
use tracing::info;

/// Routes tasks to providers based on cost tier and availability.
/// Default strategy: cheapest available provider wins.
pub struct CostRouter {
    providers: Vec<Box<dyn Provider>>,
}

impl CostRouter {
    /// Providers should be pre-sorted by cost tier (cheapest first).
    pub fn new(providers: Vec<Box<dyn Provider>>) -> Self {
        Self { providers }
    }

    /// Find a provider by explicit name.
    pub fn get_by_name(&self, name: &str) -> Option<&dyn Provider> {
        self.providers.iter().find(|p| p.name() == name).map(|p| p.as_ref())
    }

    /// Get the cheapest available provider. Falls back through tiers.
    pub async fn cheapest_available(&self) -> Option<&dyn Provider> {
        for provider in &self.providers {
            if provider.health_check().await {
                info!(
                    "Routed to {} (cost tier: {:?})",
                    provider.name(),
                    provider.cost_tier()
                );
                return Some(provider.as_ref());
            }
        }
        None
    }

    /// Resolve which provider to use for a task.
    /// If provider_name is specified, use that. Otherwise, cheapest available.
    pub async fn resolve(&self, provider_name: Option<&str>) -> Option<&dyn Provider> {
        match provider_name {
            Some(name) => self.get_by_name(name),
            None => self.cheapest_available().await,
        }
    }

    /// List all configured providers with their status.
    pub async fn list_providers(&self) -> Vec<ProviderInfo> {
        let mut infos = Vec::new();
        for provider in &self.providers {
            infos.push(ProviderInfo {
                name: provider.name().to_string(),
                default_model: provider.default_model().to_string(),
                cost_tier: provider.cost_tier(),
                healthy: provider.health_check().await,
            });
        }
        infos
    }
}

#[derive(Debug, serde::Serialize)]
pub struct ProviderInfo {
    pub name: String,
    pub default_model: String,
    pub cost_tier: CostTier,
    pub healthy: bool,
}
