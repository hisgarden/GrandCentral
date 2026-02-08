use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskStatus::Queued => write!(f, "queued"),
            TaskStatus::Running => write!(f, "running"),
            TaskStatus::Completed => write!(f, "completed"),
            TaskStatus::Failed => write!(f, "failed"),
            TaskStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub description: String,
    pub provider: String,
    pub model: Option<String>,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Task {
    pub fn new(description: String, provider: String, model: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            description,
            provider,
            model,
            status: TaskStatus::Queued,
            created_at: now,
            updated_at: now,
            error: None,
        }
    }

    pub fn branch_name(&self) -> String {
        format!("task/{}", self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_task_defaults() {
        let task = Task::new("test task".into(), "ollama".into(), None);

        assert_eq!(task.status, TaskStatus::Queued);
        assert_eq!(task.provider, "ollama");
        assert!(task.model.is_none());
        assert!(task.error.is_none());
        assert!(task.branch_name().starts_with("task/"));
    }

    #[test]
    fn test_task_serialization_roundtrip() {
        let task = Task::new("refactor auth".into(), "claude".into(), Some("claude-sonnet-4-5-20250929".into()));
        let json = serde_json::to_string_pretty(&task).unwrap();
        let deserialized: Task = serde_json::from_str(&json).unwrap();

        assert_eq!(task.id, deserialized.id);
        assert_eq!(task.description, deserialized.description);
        assert_eq!(task.provider, deserialized.provider);
        assert_eq!(task.model, deserialized.model);
        assert_eq!(task.status, deserialized.status);
    }

    #[test]
    fn test_status_display() {
        assert_eq!(TaskStatus::Queued.to_string(), "queued");
        assert_eq!(TaskStatus::Running.to_string(), "running");
        assert_eq!(TaskStatus::Completed.to_string(), "completed");
        assert_eq!(TaskStatus::Failed.to_string(), "failed");
        assert_eq!(TaskStatus::Cancelled.to_string(), "cancelled");
    }

    #[test]
    fn test_error_field_excluded_when_none() {
        let task = Task::new("test".into(), "ollama".into(), None);
        let json = serde_json::to_string(&task).unwrap();
        assert!(!json.contains("error"));
    }
}
