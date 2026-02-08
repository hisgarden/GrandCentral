pub mod task;

use anyhow::{Context, Result};
use git2::{build::CheckoutBuilder, BranchType, Repository, Signature};
use std::path::{Path, PathBuf};
use task::{Task, TaskStatus};
use tracing::{info, warn};

const TASK_FILE: &str = "task.json";
const PROMPT_FILE: &str = "prompt.md";
const RESPONSE_FILE: &str = "response.md";

/// Git-based state manager. All task state lives in Git branches — no database.
///
/// # Safety
/// libgit2 is thread-safe when access is serialized. We wrap GitStateManager in
/// a Mutex in the orchestrator to guarantee exclusive access.
pub struct GitStateManager {
    repo: Repository,
    _repo_path: PathBuf,
}

// SAFETY: git2::Repository contains a raw pointer but libgit2 is thread-safe
// when access is properly serialized (which we do via std::sync::Mutex).
unsafe impl Send for GitStateManager {}

impl GitStateManager {
    /// Open an existing Git repository for state management.
    pub fn open(repo_path: impl AsRef<Path>) -> Result<Self> {
        let repo_path = repo_path.as_ref().to_path_buf();
        let repo = Repository::open(&repo_path)
            .with_context(|| format!("Failed to open git repo at {:?}", repo_path))?;
        Ok(Self {
            repo,
            _repo_path: repo_path,
        })
    }

    /// Initialize a new Git repository for state management.
    pub fn init(repo_path: impl AsRef<Path>) -> Result<Self> {
        let repo_path = repo_path.as_ref().to_path_buf();
        let repo = Repository::init(&repo_path)
            .with_context(|| format!("Failed to init git repo at {:?}", repo_path))?;

        // Create an initial commit so branches can be created
        {
            let mut index = repo.index()?;
            let tree_id = index.write_tree()?;
            let tree = repo.find_tree(tree_id)?;
            let sig = Self::signature();
            repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])?;
        }

        Ok(Self {
            repo,
            _repo_path: repo_path,
        })
    }

    /// Create a new task. Creates a branch `task/{id}` with task.json and prompt.md.
    pub fn create_task(&self, task: &Task, prompt: &str) -> Result<()> {
        let branch_name = task.branch_name();

        // Get HEAD commit as base
        let head = self.repo.head()?.peel_to_commit()?;

        // Create the task branch
        self.repo
            .branch(&branch_name, &head, false)
            .with_context(|| format!("Failed to create branch {}", branch_name))?;

        // Write files to the branch using the index
        self.write_to_branch(
            &branch_name,
            &[
                (TASK_FILE, &serde_json::to_string_pretty(task)?),
                (PROMPT_FILE, prompt),
            ],
            &format!("Create task: {}", task.description),
        )?;

        info!("Created task {} on branch {}", task.id, branch_name);
        Ok(())
    }

    /// List all tasks, optionally filtered by status.
    pub fn list_tasks(&self, status_filter: Option<TaskStatus>) -> Result<Vec<Task>> {
        let mut tasks = Vec::new();

        for branch in self.repo.branches(Some(BranchType::Local))? {
            let (branch, _) = branch?;
            let name = branch.name()?.unwrap_or("");
            if !name.starts_with("task/") {
                continue;
            }

            match self.read_task_from_branch(name) {
                Ok(task) => {
                    if let Some(ref filter) = status_filter {
                        if &task.status == filter {
                            tasks.push(task);
                        }
                    } else {
                        tasks.push(task);
                    }
                }
                Err(e) => {
                    warn!("Failed to read task from branch {}: {}", name, e);
                }
            }
        }

        // Sort by created_at descending (newest first)
        tasks.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(tasks)
    }

    /// Get a single task by ID.
    pub fn get_task(&self, task_id: &str) -> Result<Task> {
        let branch_name = format!("task/{}", task_id);
        self.read_task_from_branch(&branch_name)
    }

    /// Get the prompt for a task.
    pub fn get_prompt(&self, task_id: &str) -> Result<String> {
        let branch_name = format!("task/{}", task_id);
        self.read_file_from_branch(&branch_name, PROMPT_FILE)
    }

    /// Get the response for a task (if completed).
    pub fn get_response(&self, task_id: &str) -> Result<Option<String>> {
        let branch_name = format!("task/{}", task_id);
        match self.read_file_from_branch(&branch_name, RESPONSE_FILE) {
            Ok(content) => Ok(Some(content)),
            Err(_) => Ok(None),
        }
    }

    /// Update task status.
    pub fn update_status(&self, task_id: &str, status: TaskStatus) -> Result<()> {
        let branch_name = format!("task/{}", task_id);
        let mut task = self.read_task_from_branch(&branch_name)?;
        task.status = status;
        task.updated_at = chrono::Utc::now();

        self.write_to_branch(
            &branch_name,
            &[(TASK_FILE, &serde_json::to_string_pretty(&task)?)],
            &format!("Update status to {}", task.status),
        )?;

        info!("Updated task {} status to {}", task_id, task.status);
        Ok(())
    }

    /// Write the LLM response and mark task as completed.
    pub fn write_response(&self, task_id: &str, response: &str) -> Result<()> {
        let branch_name = format!("task/{}", task_id);
        let mut task = self.read_task_from_branch(&branch_name)?;
        task.status = TaskStatus::Completed;
        task.updated_at = chrono::Utc::now();

        self.write_to_branch(
            &branch_name,
            &[
                (TASK_FILE, &serde_json::to_string_pretty(&task)?),
                (RESPONSE_FILE, response),
            ],
            &format!("Complete task: {}", task.description),
        )?;

        info!("Completed task {} with response", task_id);
        Ok(())
    }

    /// Mark a task as failed with an error message.
    pub fn fail_task(&self, task_id: &str, error: &str) -> Result<()> {
        let branch_name = format!("task/{}", task_id);
        let mut task = self.read_task_from_branch(&branch_name)?;
        task.status = TaskStatus::Failed;
        task.error = Some(error.to_string());
        task.updated_at = chrono::Utc::now();

        self.write_to_branch(
            &branch_name,
            &[(TASK_FILE, &serde_json::to_string_pretty(&task)?)],
            &format!("Failed task: {}", error),
        )?;

        info!("Failed task {}: {}", task_id, error);
        Ok(())
    }

    /// Archive a completed task by merging its branch into main, then deleting the branch.
    pub fn archive_task(&self, task_id: &str) -> Result<()> {
        let branch_name = format!("task/{}", task_id);

        // Get the task branch commit
        let task_branch = self.repo.find_branch(&branch_name, BranchType::Local)?;
        let task_commit = task_branch.get().peel_to_commit()?;

        // Get the main branch HEAD
        let head_commit = self.repo.head()?.peel_to_commit()?;

        // Merge task branch into HEAD
        let annotated = self.repo.find_annotated_commit(task_commit.id())?;
        self.repo.merge(
            &[&annotated],
            Some(&mut git2::MergeOptions::new()),
            Some(CheckoutBuilder::default().force()),
        )?;

        if self.repo.index()?.has_conflicts() {
            self.repo.cleanup_state()?;
            anyhow::bail!("Merge conflicts archiving task {}", task_id);
        }

        // Commit the merge
        let mut index = self.repo.index()?;
        let tree_id = index.write_tree()?;
        let tree = self.repo.find_tree(tree_id)?;
        let sig = Self::signature();
        self.repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            &format!("Archive task/{}", task_id),
            &tree,
            &[&head_commit, &task_commit],
        )?;

        // Delete the task branch
        let mut branch = self.repo.find_branch(&branch_name, BranchType::Local)?;
        branch.delete()?;

        info!("Archived and deleted branch {}", branch_name);
        Ok(())
    }

    // --- Private helpers ---

    fn signature() -> Signature<'static> {
        Signature::now("GrandCentral", "grandcentral@local").unwrap()
    }

    /// Read a file from a branch's tree by path.
    fn read_file_from_branch(&self, branch_name: &str, file_path: &str) -> Result<String> {
        let branch = self.repo.find_branch(branch_name, BranchType::Local)?;
        let commit = branch.get().peel_to_commit()?;
        let tree = commit.tree()?;
        let entry = tree
            .get_path(Path::new(file_path))
            .with_context(|| format!("File {} not found on branch {}", file_path, branch_name))?;
        let blob = self.repo.find_blob(entry.id())?;
        let content = std::str::from_utf8(blob.content())
            .with_context(|| format!("Non-UTF8 content in {}", file_path))?;
        Ok(content.to_string())
    }

    /// Read and deserialize task.json from a branch.
    fn read_task_from_branch(&self, branch_name: &str) -> Result<Task> {
        let content = self.read_file_from_branch(branch_name, TASK_FILE)?;
        let task: Task = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse task.json on branch {}", branch_name))?;
        Ok(task)
    }

    /// Write files to a branch and commit. This works entirely through Git objects
    /// (no working directory checkout required), so multiple tasks can be written concurrently.
    fn write_to_branch(
        &self,
        branch_name: &str,
        files: &[(&str, &str)],
        message: &str,
    ) -> Result<()> {
        let branch = self.repo.find_branch(branch_name, BranchType::Local)?;
        let parent_commit = branch.get().peel_to_commit()?;
        let parent_tree = parent_commit.tree()?;

        // Build a new tree with the updated files
        let mut tree_builder = self.repo.treebuilder(Some(&parent_tree))?;

        for (path, content) in files {
            let blob_id = self.repo.blob(content.as_bytes())?;
            tree_builder.insert(path, blob_id, 0o100644)?;
        }

        let tree_id = tree_builder.write()?;
        let tree = self.repo.find_tree(tree_id)?;
        let sig = Self::signature();

        // Create commit on the branch
        let branch_ref = format!("refs/heads/{}", branch_name);
        self.repo.commit(
            Some(&branch_ref),
            &sig,
            &sig,
            message,
            &tree,
            &[&parent_commit],
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup() -> (TempDir, GitStateManager) {
        let dir = TempDir::new().unwrap();
        let manager = GitStateManager::init(dir.path()).unwrap();
        (dir, manager)
    }

    #[test]
    fn test_create_and_get_task() {
        let (_dir, manager) = setup();
        let task = Task::new(
            "add tests".into(),
            "ollama".into(),
            Some("qwen2.5-coder:14b".into()),
        );
        let task_id = task.id.clone();

        manager
            .create_task(&task, "Write unit tests for auth module")
            .unwrap();

        let retrieved = manager.get_task(&task_id).unwrap();
        assert_eq!(retrieved.id, task_id);
        assert_eq!(retrieved.description, "add tests");
        assert_eq!(retrieved.provider, "ollama");
        assert_eq!(retrieved.status, TaskStatus::Queued);
    }

    #[test]
    fn test_get_prompt() {
        let (_dir, manager) = setup();
        let task = Task::new("refactor".into(), "claude".into(), None);
        let task_id = task.id.clone();
        let prompt = "Refactor the authentication module to use SOLID principles";

        manager.create_task(&task, prompt).unwrap();

        let retrieved_prompt = manager.get_prompt(&task_id).unwrap();
        assert_eq!(retrieved_prompt, prompt);
    }

    #[test]
    fn test_list_tasks() {
        let (_dir, manager) = setup();

        let t1 = Task::new("task one".into(), "ollama".into(), None);
        let t2 = Task::new("task two".into(), "deepinfra".into(), None);
        manager.create_task(&t1, "prompt 1").unwrap();
        manager.create_task(&t2, "prompt 2").unwrap();

        let all = manager.list_tasks(None).unwrap();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_list_tasks_with_filter() {
        let (_dir, manager) = setup();

        let t1 = Task::new("task one".into(), "ollama".into(), None);
        let t2 = Task::new("task two".into(), "ollama".into(), None);
        let t2_id = t2.id.clone();
        manager.create_task(&t1, "prompt 1").unwrap();
        manager.create_task(&t2, "prompt 2").unwrap();

        // Mark t2 as running
        manager.update_status(&t2_id, TaskStatus::Running).unwrap();

        let queued = manager.list_tasks(Some(TaskStatus::Queued)).unwrap();
        assert_eq!(queued.len(), 1);

        let running = manager.list_tasks(Some(TaskStatus::Running)).unwrap();
        assert_eq!(running.len(), 1);
        assert_eq!(running[0].id, t2_id);
    }

    #[test]
    fn test_update_status() {
        let (_dir, manager) = setup();
        let task = Task::new("test".into(), "ollama".into(), None);
        let task_id = task.id.clone();

        manager.create_task(&task, "prompt").unwrap();
        manager
            .update_status(&task_id, TaskStatus::Running)
            .unwrap();

        let updated = manager.get_task(&task_id).unwrap();
        assert_eq!(updated.status, TaskStatus::Running);
    }

    #[test]
    fn test_write_response_completes_task() {
        let (_dir, manager) = setup();
        let task = Task::new("test".into(), "ollama".into(), None);
        let task_id = task.id.clone();

        manager.create_task(&task, "What is Rust?").unwrap();
        manager
            .update_status(&task_id, TaskStatus::Running)
            .unwrap();
        manager
            .write_response(&task_id, "Rust is a systems programming language.")
            .unwrap();

        let completed = manager.get_task(&task_id).unwrap();
        assert_eq!(completed.status, TaskStatus::Completed);

        let response = manager.get_response(&task_id).unwrap();
        assert_eq!(
            response,
            Some("Rust is a systems programming language.".to_string())
        );
    }

    #[test]
    fn test_fail_task() {
        let (_dir, manager) = setup();
        let task = Task::new("test".into(), "claude".into(), None);
        let task_id = task.id.clone();

        manager.create_task(&task, "prompt").unwrap();
        manager
            .update_status(&task_id, TaskStatus::Running)
            .unwrap();
        manager.fail_task(&task_id, "Provider timeout").unwrap();

        let failed = manager.get_task(&task_id).unwrap();
        assert_eq!(failed.status, TaskStatus::Failed);
        assert_eq!(failed.error, Some("Provider timeout".to_string()));
    }

    #[test]
    fn test_archive_task() {
        let (_dir, manager) = setup();
        let task = Task::new("test".into(), "ollama".into(), None);
        let task_id = task.id.clone();

        manager.create_task(&task, "prompt").unwrap();
        manager.write_response(&task_id, "done").unwrap();
        manager.archive_task(&task_id).unwrap();

        // Branch should be deleted
        let result = manager.get_task(&task_id);
        assert!(result.is_err());

        // No task branches left
        let tasks = manager.list_tasks(None).unwrap();
        assert!(tasks.is_empty());
    }

    #[test]
    fn test_response_none_when_not_completed() {
        let (_dir, manager) = setup();
        let task = Task::new("test".into(), "ollama".into(), None);
        let task_id = task.id.clone();

        manager.create_task(&task, "prompt").unwrap();

        let response = manager.get_response(&task_id).unwrap();
        assert!(response.is_none());
    }

    #[test]
    fn test_concurrent_task_creation() {
        let (_dir, manager) = setup();

        // Create multiple tasks — each gets its own branch, no conflicts
        for i in 0..5 {
            let task = Task::new(format!("task {}", i), "ollama".into(), None);
            manager
                .create_task(&task, &format!("prompt {}", i))
                .unwrap();
        }

        let tasks = manager.list_tasks(None).unwrap();
        assert_eq!(tasks.len(), 5);
    }
}
