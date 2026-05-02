#![allow(clippy::must_use_candidate, clippy::unnecessary_map_or)]
//! In-memory task registry for sub-agent task lifecycle management.

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::team_cron_registry::TeamCapability;
use crate::{validate_packet, TaskPacket, TaskPacketValidationError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Created,
    Running,
    Completed,
    Failed,
    Stopped,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    High,
    #[default]
    Normal,
    Low,
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Created => write!(f, "created"),
            Self::Running => write!(f, "running"),
            Self::Completed => write!(f, "completed"),
            Self::Failed => write!(f, "failed"),
            Self::Stopped => write!(f, "stopped"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub task_id: String,
    pub prompt: String,
    pub description: Option<String>,
    pub task_packet: Option<TaskPacket>,
    pub status: TaskStatus,
    #[serde(default)]
    pub priority: TaskPriority,
    pub created_at: u64,
    pub updated_at: u64,
    pub messages: Vec<TaskMessage>,
    pub output: String,
    pub team_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_capability: Option<TeamCapability>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovered_at: Option<u64>,
    /// When set, this task is not runnable until the predecessor reaches [`TaskStatus::Completed`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_after_task_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMessage {
    pub role: String,
    pub content: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskRegistry {
    inner: Arc<Mutex<RegistryInner>>,
}

#[derive(Debug, Default)]
struct RegistryInner {
    tasks: HashMap<String, Task>,
    counter: u64,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl TaskRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(&self, prompt: &str, description: Option<&str>) -> Task {
        self.create_task(
            prompt.to_owned(),
            description.map(str::to_owned),
            None,
            None,
            TaskPriority::Normal,
            None,
        )
    }

    pub fn create_with_capability(
        &self,
        prompt: &str,
        description: Option<&str>,
        required_capability: TeamCapability,
    ) -> Task {
        self.create_task(
            prompt.to_owned(),
            description.map(str::to_owned),
            None,
            Some(required_capability),
            TaskPriority::Normal,
            None,
        )
    }

    pub fn create_with_priority(
        &self,
        prompt: &str,
        description: Option<&str>,
        priority: TaskPriority,
    ) -> Task {
        self.create_task(
            prompt.to_owned(),
            description.map(str::to_owned),
            None,
            None,
            priority,
            None,
        )
    }

    /// Create a capability-backed task optionally gated behind another task completing first.
    pub fn create_with_capability_after_task(
        &self,
        prompt: &str,
        description: Option<&str>,
        required_capability: TeamCapability,
        priority: TaskPriority,
        pending_after_task_id: Option<&str>,
    ) -> Task {
        self.create_task(
            prompt.to_owned(),
            description.map(str::to_owned),
            None,
            Some(required_capability),
            priority,
            pending_after_task_id.map(str::to_owned),
        )
    }

    pub fn create_from_packet(
        &self,
        packet: TaskPacket,
    ) -> Result<Task, TaskPacketValidationError> {
        let packet = validate_packet(packet)?.into_inner();
        Ok(self.create_task(
            packet.objective.clone(),
            Some(packet.scope.clone()),
            Some(packet),
            None,
            TaskPriority::Normal,
            None,
        ))
    }

    fn create_task(
        &self,
        prompt: String,
        description: Option<String>,
        task_packet: Option<TaskPacket>,
        required_capability: Option<TeamCapability>,
        priority: TaskPriority,
        pending_after_task_id: Option<String>,
    ) -> Task {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        inner.counter += 1;
        let ts = now_secs();
        let task_id = format!("task_{:08x}_{}", ts, inner.counter);
        let task = Task {
            task_id: task_id.clone(),
            prompt,
            description,
            task_packet,
            status: TaskStatus::Created,
            priority,
            created_at: ts,
            updated_at: ts,
            messages: Vec::new(),
            output: String::new(),
            team_id: None,
            required_capability,
            recovered_at: None,
            pending_after_task_id,
        };
        inner.tasks.insert(task_id, task.clone());
        task
    }

    pub fn get(&self, task_id: &str) -> Option<Task> {
        let inner = self.inner.lock().expect("registry lock poisoned");
        inner.tasks.get(task_id).cloned()
    }

    pub fn list(&self, status_filter: Option<TaskStatus>) -> Vec<Task> {
        let inner = self.inner.lock().expect("registry lock poisoned");
        inner
            .tasks
            .values()
            .filter(|t| status_filter.map_or(true, |s| t.status == s))
            .cloned()
            .collect()
    }

    #[must_use]
    pub fn next_runnable_task(&self) -> Option<Task> {
        let inner = self.inner.lock().expect("registry lock poisoned");
        inner
            .tasks
            .values()
            .filter(|task| dependency_satisfied(&inner.tasks, task))
            .filter_map(|task| runnable_rank(task.status).map(|rank| (rank, task)))
            .min_by(|(rank_a, task_a), (rank_b, task_b)| {
                task_a
                    .priority
                    .cmp(&task_b.priority)
                    .then_with(|| {
                        rank_a
                            .cmp(rank_b)
                            .then_with(|| task_a.created_at.cmp(&task_b.created_at))
                    })
                    .then_with(|| task_a.task_id.cmp(&task_b.task_id))
            })
            .map(|(_, task)| task.clone())
    }

    pub fn running_count_for_team(&self, team_id: &str) -> usize {
        let inner = self.inner.lock().expect("registry lock poisoned");
        inner
            .tasks
            .values()
            .filter(|task| task.team_id.as_deref() == Some(team_id))
            .filter(|task| task.status == TaskStatus::Running)
            .count()
    }

    pub fn stop(&self, task_id: &str) -> Result<Task, String> {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        {
            let task = inner
                .tasks
                .get_mut(task_id)
                .ok_or_else(|| format!("task not found: {task_id}"))?;
            Self::validate_transition(task.status, TaskStatus::Stopped).map_err(|error| {
                format!(
                    "task {task_id} cannot transition from {} to stopped: {error}",
                    task.status
                )
            })?;
            task.status = TaskStatus::Stopped;
            task.updated_at = now_secs();
        }
        Self::cascade_dependents_after_terminal_blocker(&mut inner, task_id);
        inner
            .tasks
            .get(task_id)
            .cloned()
            .ok_or_else(|| format!("task not found: {task_id}"))
    }

    pub fn update(&self, task_id: &str, message: &str) -> Result<Task, String> {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        let task = inner
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| format!("task not found: {task_id}"))?;

        task.messages.push(TaskMessage {
            role: String::from("user"),
            content: message.to_owned(),
            timestamp: now_secs(),
        });
        task.updated_at = now_secs();
        Ok(task.clone())
    }

    pub fn output(&self, task_id: &str) -> Result<String, String> {
        let inner = self.inner.lock().expect("registry lock poisoned");
        let task = inner
            .tasks
            .get(task_id)
            .ok_or_else(|| format!("task not found: {task_id}"))?;
        Ok(task.output.clone())
    }

    pub fn append_output(&self, task_id: &str, output: &str) -> Result<(), String> {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        let task = inner
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| format!("task not found: {task_id}"))?;
        task.output.push_str(output);
        task.updated_at = now_secs();
        Ok(())
    }

    pub fn set_status(&self, task_id: &str, status: TaskStatus) -> Result<(), String> {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        let should_cascade = matches!(status, TaskStatus::Failed | TaskStatus::Stopped);
        {
            let task = inner
                .tasks
                .get_mut(task_id)
                .ok_or_else(|| format!("task not found: {task_id}"))?;
            Self::validate_transition(task.status, status).map_err(|error| {
                format!(
                    "task {task_id} cannot transition from {} to {}: {error}",
                    task.status, status
                )
            })?;
            task.status = status;
            task.updated_at = now_secs();
        }
        if should_cascade {
            Self::cascade_dependents_after_terminal_blocker(&mut inner, task_id);
        }
        Ok(())
    }

    /// When a task ends in [`TaskStatus::Failed`] or [`TaskStatus::Stopped`],
    /// dependents that were waiting on it can never run; mark them failed so
    /// orchestration does not sit forever with unrunnable `Created` tasks.
    fn cascade_dependents_after_terminal_blocker(inner: &mut RegistryInner, blocker_id: &str) {
        let ts = now_secs();
        let mut queue = vec![blocker_id.to_string()];
        while let Some(blocker) = queue.pop() {
            let dependents: Vec<String> = inner
                .tasks
                .values()
                .filter(|t| {
                    t.pending_after_task_id.as_deref() == Some(blocker.as_str())
                        && matches!(t.status, TaskStatus::Created | TaskStatus::Running)
                })
                .map(|t| t.task_id.clone())
                .collect();
            for dep_id in dependents {
                let Some(dep) = inner.tasks.get_mut(&dep_id) else {
                    continue;
                };
                if !matches!(dep.status, TaskStatus::Created | TaskStatus::Running) {
                    continue;
                }
                dep.status = TaskStatus::Failed;
                dep.updated_at = ts;
                let _ = write!(
                    dep.output,
                    "\n[cascade] blocked because predecessor `{blocker}` did not complete successfully.\n"
                );
                queue.push(dep_id);
            }
        }
    }

    fn validate_transition(from: TaskStatus, to: TaskStatus) -> Result<(), &'static str> {
        if from == to {
            return match from {
                TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Stopped => {
                    Err("terminal states are immutable")
                }
                TaskStatus::Created | TaskStatus::Running => Ok(()),
            };
        }

        let allowed = matches!(
            (from, to),
            (
                TaskStatus::Created,
                TaskStatus::Running
                    | TaskStatus::Completed
                    | TaskStatus::Failed
                    | TaskStatus::Stopped
            ) | (
                TaskStatus::Running,
                TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Stopped
            )
        );

        if allowed {
            Ok(())
        } else {
            Err("illegal transition from terminal or incompatible state")
        }
    }

    pub fn assign_team(&self, task_id: &str, team_id: &str) -> Result<(), String> {
        self.assign_team_with_capabilities(task_id, team_id, &[])
    }

    pub fn assign_team_with_capabilities(
        &self,
        task_id: &str,
        team_id: &str,
        team_capabilities: &[TeamCapability],
    ) -> Result<(), String> {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        let task = inner
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| format!("task not found: {task_id}"))?;
        if let Some(required) = task.required_capability {
            if !team_capabilities.contains(&required) {
                return Err(format!(
                    "team {team_id} missing required capability: {required}"
                ));
            }
        }
        task.team_id = Some(team_id.to_owned());
        task.updated_at = now_secs();
        Ok(())
    }

    pub fn remove(&self, task_id: &str) -> Option<Task> {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        inner.tasks.remove(task_id)
    }

    #[must_use]
    pub fn snapshot_tasks(&self) -> Vec<Task> {
        let inner = self.inner.lock().expect("registry lock poisoned");
        let mut tasks = inner.tasks.values().cloned().collect::<Vec<_>>();
        tasks.sort_by(|left, right| left.task_id.cmp(&right.task_id));
        tasks
    }

    pub fn restore_snapshot(&self, tasks: Vec<Task>) -> usize {
        let mut inner = self.inner.lock().expect("registry lock poisoned");
        let recovered_at = now_secs();
        let mut recovered = 0usize;
        let mut max_counter = inner.counter;

        for mut task in tasks {
            if matches!(task.status, TaskStatus::Created | TaskStatus::Running) {
                task.recovered_at = Some(recovered_at);
                recovered += 1;
            }
            if let Some(counter) = parse_task_counter(&task.task_id) {
                max_counter = max_counter.max(counter);
            }
            inner.tasks.insert(task.task_id.clone(), task);
        }
        inner.counter = max_counter;
        recovered
    }

    #[must_use]
    pub fn len(&self) -> usize {
        let inner = self.inner.lock().expect("registry lock poisoned");
        inner.tasks.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn dependency_satisfied(tasks: &HashMap<String, Task>, task: &Task) -> bool {
    let Some(dep_id) = task.pending_after_task_id.as_deref() else {
        return true;
    };
    match tasks.get(dep_id) {
        Some(dep) => dep.status == TaskStatus::Completed,
        None => false,
    }
}

fn runnable_rank(status: TaskStatus) -> Option<u8> {
    match status {
        TaskStatus::Created => Some(0),
        TaskStatus::Running => Some(1),
        TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Stopped => None,
    }
}

fn parse_task_counter(task_id: &str) -> Option<u64> {
    let (_, counter_raw) = task_id.rsplit_once('_')?;
    counter_raw.parse::<u64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_retrieves_tasks() {
        let registry = TaskRegistry::new();
        let task = registry.create("Do something", Some("A test task"));
        assert_eq!(task.status, TaskStatus::Created);
        assert_eq!(task.prompt, "Do something");
        assert_eq!(task.description.as_deref(), Some("A test task"));
        assert_eq!(task.task_packet, None);
        assert_eq!(task.required_capability, None);

        let fetched = registry.get(&task.task_id).expect("task should exist");
        assert_eq!(fetched.task_id, task.task_id);
    }

    #[test]
    fn next_runnable_prefers_created_before_running() {
        let registry = TaskRegistry::new();
        let running = registry.create("already running", None);
        registry
            .set_status(&running.task_id, TaskStatus::Running)
            .expect("created should transition to running");
        let created = registry.create("fresh task", None);

        let next = registry
            .next_runnable_task()
            .expect("should find runnable task");
        assert_eq!(next.task_id, created.task_id);
        assert_eq!(next.status, TaskStatus::Created);
    }

    #[test]
    fn next_runnable_prefers_high_priority_before_normal() {
        let registry = TaskRegistry::new();
        let normal = registry.create_with_priority("normal", None, TaskPriority::Normal);
        let high = registry.create_with_priority("high", None, TaskPriority::High);

        let next = registry
            .next_runnable_task()
            .expect("should find runnable task");
        assert_eq!(next.task_id, high.task_id);
        assert_ne!(next.task_id, normal.task_id);
    }

    #[test]
    fn next_runnable_returns_oldest_created_task_deterministically() {
        let registry = TaskRegistry::new();
        let first = registry.create("first", None);
        let second = registry.create("second", None);

        let next = registry
            .next_runnable_task()
            .expect("should find runnable task");
        assert_eq!(next.task_id, first.task_id);
        assert_ne!(next.task_id, second.task_id);
    }

    #[test]
    fn next_runnable_skips_tasks_waiting_on_incomplete_predecessor() {
        use crate::team_cron_registry::TeamCapability;

        let registry = TaskRegistry::new();
        let first = registry.create_with_capability_after_task(
            "plan",
            Some("step-a"),
            TeamCapability::Planner,
            TaskPriority::Normal,
            None,
        );
        let second = registry.create_with_capability_after_task(
            "execute",
            Some("step-b"),
            TeamCapability::Executor,
            TaskPriority::Normal,
            Some(&first.task_id),
        );

        let next = registry
            .next_runnable_task()
            .expect("first step should be runnable");
        assert_eq!(next.task_id, first.task_id);
        assert_ne!(next.task_id, second.task_id);

        registry
            .set_status(&first.task_id, TaskStatus::Completed)
            .expect("complete first");
        let after = registry
            .next_runnable_task()
            .expect("second step becomes runnable");
        assert_eq!(after.task_id, second.task_id);
    }

    #[test]
    fn predecessor_failed_or_stopped_cascades_to_dependent_tasks() {
        use crate::team_cron_registry::TeamCapability;

        let registry = TaskRegistry::new();
        let first = registry.create_with_capability_after_task(
            "plan",
            Some("step-a"),
            TeamCapability::Planner,
            TaskPriority::Normal,
            None,
        );
        let second = registry.create_with_capability_after_task(
            "execute",
            Some("step-b"),
            TeamCapability::Executor,
            TaskPriority::Normal,
            Some(&first.task_id),
        );
        let third = registry.create_with_capability_after_task(
            "verify",
            Some("step-c"),
            TeamCapability::Reviewer,
            TaskPriority::Normal,
            Some(&second.task_id),
        );

        registry
            .set_status(&first.task_id, TaskStatus::Failed)
            .expect("mark first failed");
        let second_after = registry.get(&second.task_id).expect("second task");
        assert_eq!(second_after.status, TaskStatus::Failed);
        assert!(second_after.output.contains("[cascade]"));

        let third_after = registry.get(&third.task_id).expect("third task");
        assert_eq!(third_after.status, TaskStatus::Failed);

        assert!(registry.next_runnable_task().is_none());
    }

    #[test]
    fn next_runnable_returns_none_for_terminal_only_registry() {
        let registry = TaskRegistry::new();
        let task = registry.create("done", None);
        registry
            .set_status(&task.task_id, TaskStatus::Completed)
            .expect("created should transition to completed");

        assert!(registry.next_runnable_task().is_none());
    }

    #[test]
    fn creates_task_from_packet() {
        let registry = TaskRegistry::new();
        let packet = TaskPacket {
            objective: "Ship task packet support".to_string(),
            scope: "runtime/task system".to_string(),
            repo: "claw-code-parity".to_string(),
            branch_policy: "origin/main only".to_string(),
            acceptance_tests: vec!["cargo test --workspace".to_string()],
            commit_policy: "single commit".to_string(),
            reporting_contract: "print commit sha".to_string(),
            escalation_policy: "manual escalation".to_string(),
        };

        let task = registry
            .create_from_packet(packet.clone())
            .expect("packet-backed task should be created");

        assert_eq!(task.prompt, packet.objective);
        assert_eq!(task.description.as_deref(), Some("runtime/task system"));
        assert_eq!(task.task_packet, Some(packet.clone()));

        let fetched = registry.get(&task.task_id).expect("task should exist");
        assert_eq!(fetched.task_packet, Some(packet));
    }

    #[test]
    fn lists_tasks_with_optional_filter() {
        let registry = TaskRegistry::new();
        registry.create("Task A", None);
        let task_b = registry.create("Task B", None);
        registry
            .set_status(&task_b.task_id, TaskStatus::Running)
            .expect("set status should succeed");

        let all = registry.list(None);
        assert_eq!(all.len(), 2);

        let running = registry.list(Some(TaskStatus::Running));
        assert_eq!(running.len(), 1);
        assert_eq!(running[0].task_id, task_b.task_id);

        let created = registry.list(Some(TaskStatus::Created));
        assert_eq!(created.len(), 1);
    }

    #[test]
    fn stops_running_task() {
        let registry = TaskRegistry::new();
        let task = registry.create("Stoppable", None);
        registry
            .set_status(&task.task_id, TaskStatus::Running)
            .unwrap();

        let stopped = registry.stop(&task.task_id).expect("stop should succeed");
        assert_eq!(stopped.status, TaskStatus::Stopped);

        // Stopping again should fail
        let result = registry.stop(&task.task_id);
        assert!(result.is_err());
    }

    #[test]
    fn updates_task_with_messages() {
        let registry = TaskRegistry::new();
        let task = registry.create("Messageable", None);
        let updated = registry
            .update(&task.task_id, "Here's more context")
            .expect("update should succeed");
        assert_eq!(updated.messages.len(), 1);
        assert_eq!(updated.messages[0].content, "Here's more context");
        assert_eq!(updated.messages[0].role, "user");
    }

    #[test]
    fn appends_and_retrieves_output() {
        let registry = TaskRegistry::new();
        let task = registry.create("Output task", None);
        registry
            .append_output(&task.task_id, "line 1\n")
            .expect("append should succeed");
        registry
            .append_output(&task.task_id, "line 2\n")
            .expect("append should succeed");

        let output = registry.output(&task.task_id).expect("output should exist");
        assert_eq!(output, "line 1\nline 2\n");
    }

    #[test]
    fn assigns_team_and_removes_task() {
        let registry = TaskRegistry::new();
        let task = registry.create("Team task", None);
        registry
            .assign_team(&task.task_id, "team_abc")
            .expect("assign should succeed");

        let fetched = registry.get(&task.task_id).unwrap();
        assert_eq!(fetched.team_id.as_deref(), Some("team_abc"));

        let removed = registry.remove(&task.task_id);
        assert!(removed.is_some());
        assert!(registry.get(&task.task_id).is_none());
        assert!(registry.is_empty());
    }

    #[test]
    fn rejects_operations_on_missing_task() {
        let registry = TaskRegistry::new();
        assert!(registry.stop("nonexistent").is_err());
        assert!(registry.update("nonexistent", "msg").is_err());
        assert!(registry.output("nonexistent").is_err());
        assert!(registry.append_output("nonexistent", "data").is_err());
        assert!(registry
            .set_status("nonexistent", TaskStatus::Running)
            .is_err());
    }

    #[test]
    fn task_status_display_all_variants() {
        // given
        let cases = [
            (TaskStatus::Created, "created"),
            (TaskStatus::Running, "running"),
            (TaskStatus::Completed, "completed"),
            (TaskStatus::Failed, "failed"),
            (TaskStatus::Stopped, "stopped"),
        ];

        // when
        let rendered: Vec<_> = cases
            .into_iter()
            .map(|(status, expected)| (status.to_string(), expected))
            .collect();

        // then
        assert_eq!(
            rendered,
            vec![
                ("created".to_string(), "created"),
                ("running".to_string(), "running"),
                ("completed".to_string(), "completed"),
                ("failed".to_string(), "failed"),
                ("stopped".to_string(), "stopped"),
            ]
        );
    }

    #[test]
    fn stop_rejects_completed_task() {
        // given
        let registry = TaskRegistry::new();
        let task = registry.create("done", None);
        registry
            .set_status(&task.task_id, TaskStatus::Completed)
            .expect("set status should succeed");

        // when
        let result = registry.stop(&task.task_id);

        // then
        let error = result.expect_err("completed task should be rejected");
        assert!(error.contains("cannot transition"));
        assert!(error.contains("completed"));
    }

    #[test]
    fn stop_rejects_failed_task() {
        // given
        let registry = TaskRegistry::new();
        let task = registry.create("failed", None);
        registry
            .set_status(&task.task_id, TaskStatus::Failed)
            .expect("set status should succeed");

        // when
        let result = registry.stop(&task.task_id);

        // then
        let error = result.expect_err("failed task should be rejected");
        assert!(error.contains("cannot transition"));
        assert!(error.contains("failed"));
    }

    #[test]
    fn set_status_rejects_terminal_to_running_transition() {
        let registry = TaskRegistry::new();
        let task = registry.create("terminal", None);
        registry
            .set_status(&task.task_id, TaskStatus::Completed)
            .expect("set status should succeed");

        let error = registry
            .set_status(&task.task_id, TaskStatus::Running)
            .expect_err("terminal task should not return to running");
        assert!(error.contains("cannot transition"));
        assert!(error.contains("completed"));
        assert!(error.contains("running"));
    }

    #[test]
    fn set_status_allows_running_to_completed_transition() {
        let registry = TaskRegistry::new();
        let task = registry.create("happy path", None);
        registry
            .set_status(&task.task_id, TaskStatus::Running)
            .expect("created should transition to running");
        registry
            .set_status(&task.task_id, TaskStatus::Completed)
            .expect("running should transition to completed");

        let fetched = registry.get(&task.task_id).expect("task should exist");
        assert_eq!(fetched.status, TaskStatus::Completed);
    }

    #[test]
    fn stop_succeeds_from_created_state() {
        // given
        let registry = TaskRegistry::new();
        let task = registry.create("created task", None);

        // when
        let stopped = registry.stop(&task.task_id).expect("stop should succeed");

        // then
        assert_eq!(stopped.status, TaskStatus::Stopped);
        assert!(stopped.updated_at >= task.updated_at);
    }

    #[test]
    fn new_registry_is_empty() {
        // given
        let registry = TaskRegistry::new();

        // when
        let all_tasks = registry.list(None);

        // then
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
        assert!(all_tasks.is_empty());
    }

    #[test]
    fn create_without_description() {
        // given
        let registry = TaskRegistry::new();

        // when
        let task = registry.create("Do the thing", None);

        // then
        assert!(task.task_id.starts_with("task_"));
        assert_eq!(task.description, None);
        assert_eq!(task.task_packet, None);
        assert_eq!(task.priority, TaskPriority::Normal);
        assert!(task.messages.is_empty());
        assert!(task.output.is_empty());
        assert_eq!(task.team_id, None);
        assert_eq!(task.recovered_at, None);
    }

    #[test]
    fn remove_nonexistent_returns_none() {
        // given
        let registry = TaskRegistry::new();

        // when
        let removed = registry.remove("missing");

        // then
        assert!(removed.is_none());
    }

    #[test]
    fn assign_team_rejects_missing_task() {
        // given
        let registry = TaskRegistry::new();

        // when
        let result = registry.assign_team("missing", "team_123");

        // then
        let error = result.expect_err("missing task should be rejected");
        assert_eq!(error, "task not found: missing");
    }

    #[test]
    fn assign_team_rejects_missing_required_capability() {
        let registry = TaskRegistry::new();
        let task = registry.create_with_capability(
            "Needs planner",
            Some("route planning"),
            TeamCapability::Planner,
        );

        let error = registry
            .assign_team_with_capabilities(&task.task_id, "team_exec", &[TeamCapability::Executor])
            .expect_err("missing capability should be rejected");
        assert_eq!(
            error,
            "team team_exec missing required capability: planner".to_string()
        );
    }

    #[test]
    fn assign_team_accepts_matching_required_capability() {
        let registry = TaskRegistry::new();
        let task = registry.create_with_capability(
            "Needs review",
            Some("final review"),
            TeamCapability::Reviewer,
        );

        registry
            .assign_team_with_capabilities(
                &task.task_id,
                "team_review",
                &[TeamCapability::Reviewer, TeamCapability::Analysis],
            )
            .expect("matching capability should be accepted");

        let fetched = registry.get(&task.task_id).expect("task should exist");
        assert_eq!(fetched.team_id.as_deref(), Some("team_review"));
    }

    #[test]
    fn running_count_for_team_only_counts_running_tasks() {
        let registry = TaskRegistry::new();
        let a = registry.create("a", None);
        let b = registry.create("b", None);
        let c = registry.create("c", None);
        registry
            .assign_team(&a.task_id, "team_a")
            .expect("assign a");
        registry
            .assign_team(&b.task_id, "team_a")
            .expect("assign b");
        registry
            .assign_team(&c.task_id, "team_a")
            .expect("assign c");
        registry
            .set_status(&a.task_id, TaskStatus::Running)
            .expect("a running");
        registry
            .set_status(&b.task_id, TaskStatus::Completed)
            .expect("b completed");

        assert_eq!(registry.running_count_for_team("team_a"), 1);
    }

    #[test]
    fn snapshot_and_restore_marks_non_terminal_tasks_as_recovered() {
        let original = TaskRegistry::new();
        let created = original.create("created", None);
        let running = original.create("running", None);
        original
            .set_status(&running.task_id, TaskStatus::Running)
            .expect("created should transition to running");
        let completed = original.create("completed", None);
        original
            .set_status(&completed.task_id, TaskStatus::Completed)
            .expect("created should transition to completed");

        let snapshot = original.snapshot_tasks();
        let restored = TaskRegistry::new();
        let recovered_count = restored.restore_snapshot(snapshot);

        assert_eq!(recovered_count, 2);
        assert!(restored
            .get(&created.task_id)
            .expect("created task should restore")
            .recovered_at
            .is_some());
        assert!(restored
            .get(&running.task_id)
            .expect("running task should restore")
            .recovered_at
            .is_some());
        assert!(restored
            .get(&completed.task_id)
            .expect("completed task should restore")
            .recovered_at
            .is_none());
    }
}
