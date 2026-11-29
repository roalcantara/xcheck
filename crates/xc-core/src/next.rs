//! Selecting, ordering, and annotating open tasks for `xc next`.

use crate::date::{Date, parse_day};
use crate::model::{Priority, ProjectDoc, Status, Task};
use crate::query::Query;
use std::cmp::Ordering;
use std::collections::HashMap;

/// Why an open task is waiting, if at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waiting {
    No,
    Blocked,
    Depends,
}

/// One open task ready to render in `xc next`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry<'a> {
    pub task: &'a Task,
    pub urgency: Option<f64>,
    pub waiting: Waiting,
}

/// Returns open tasks matching `query` as of `today`, ordered in-progress first, then by urgency, priority, then ID.
#[must_use]
pub fn next<'a>(doc: &'a ProjectDoc, query: &Query, today: Date) -> Vec<Entry<'a>> {
    let statuses: HashMap<&str, Status> = doc.tasks.iter().map(|task| (task.id.as_str(), task.status)).collect();

    let mut entries: Vec<Entry<'a>> = doc
        .tasks
        .iter()
        .filter(|task| is_open(task, today) && query.matches(task, today))
        .map(|task| Entry {
            task,
            urgency: task_urgency(task),
            waiting: task_waiting(task, &statuses),
        })
        .collect();

    if query.sort.is_empty() {
        entries.sort_by(compare_entries);
    } else {
        entries.sort_by(|a, b| crate::sort::compare_entries(a, b, &query.sort));
    }
    entries
}

fn is_open(task: &Task, today: Date) -> bool {
    if task.status == Status::Done {
        return false;
    }
    let wait_day = task
        .extra
        .get("wait")
        .and_then(serde_yaml_ng::Value::as_str)
        .and_then(parse_day);
    wait_day.is_none_or(|day| day <= today)
}

fn task_urgency(task: &Task) -> Option<f64> {
    task.meta
        .get("urgency")
        .and_then(serde_json::Value::as_f64)
        .filter(|v| !v.is_nan())
}

fn task_waiting(task: &Task, statuses: &HashMap<&str, Status>) -> Waiting {
    if task.status == Status::Blocked {
        return Waiting::Blocked;
    }
    let has_open_dep = task
        .extra
        .get("depends")
        .and_then(serde_yaml_ng::Value::as_sequence)
        .is_some_and(|deps| {
            deps.iter()
                .filter_map(serde_yaml_ng::Value::as_str)
                .any(|id| statuses.get(id).is_some_and(|status| *status != Status::Done))
        });
    if has_open_dep { Waiting::Depends } else { Waiting::No }
}

fn compare_entries(a: &Entry<'_>, b: &Entry<'_>) -> Ordering {
    status_rank(a.task.status)
        .cmp(&status_rank(b.task.status))
        .then_with(|| compare_urgency(a.urgency, b.urgency))
        .then_with(|| priority_rank(a.task.priority).cmp(&priority_rank(b.task.priority)))
        .then_with(|| a.task.id.cmp(&b.task.id))
}

fn status_rank(status: Status) -> u8 {
    match status {
        Status::InProgress => 0,
        Status::Todo | Status::Blocked | Status::Done => 1,
    }
}

fn compare_urgency(a: Option<f64>, b: Option<f64>) -> Ordering {
    match (a, b) {
        (Some(lhs), Some(rhs)) => rhs.total_cmp(&lhs),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn priority_rank(priority: Option<Priority>) -> u8 {
    match priority {
        Some(Priority::High) => 0,
        Some(Priority::Medium) => 1,
        Some(Priority::Low) => 2,
        None => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ProjectDoc, Status, Task};
    use jiff::civil::date;

    #[test]
    fn sorts_by_due_missing_last_and_ties_by_id() {
        let mut t1 = Task::new("bbbb", "Late");
        t1.due = Some("2026-12-10".into());
        let mut t2 = Task::new("aaaa", "Early A");
        t2.due = Some("2026-12-01".into());
        let mut t3 = Task::new("cccc", "Early C");
        t3.due = Some("2026-12-01".into());
        let t4 = Task::new("0001", "No due");

        let doc = ProjectDoc {
            tasks: vec![t1, t3, t4, t2],
            ..ProjectDoc::default()
        };
        let today = date(2026, 11, 28);

        let asc = Query::parse(&["sort:due+"]).unwrap_or_else(|e| panic!("{e}"));
        let asc_ids: Vec<&str> = next(&doc, &asc, today).iter().map(|e| e.task.id.as_str()).collect();
        assert_eq!(asc_ids, ["aaaa", "cccc", "bbbb", "0001"]);

        let desc = Query::parse(&["sort:due-"]).unwrap_or_else(|e| panic!("{e}"));
        let desc_ids: Vec<&str> = next(&doc, &desc, today).iter().map(|e| e.task.id.as_str()).collect();
        assert_eq!(desc_ids, ["bbbb", "aaaa", "cccc", "0001"]);
    }

    #[test]
    fn sorts_by_status_and_created() {
        let mut t_blocked = Task::new("aaaa", "Blocked");
        t_blocked.status = Status::Blocked;
        t_blocked.created = Some("2026-11-02".into());

        let mut t_todo = Task::new("bbbb", "Todo");
        t_todo.status = Status::Todo;
        t_todo.created = Some("2026-11-01".into());

        let mut t_doing = Task::new("cccc", "Doing");
        t_doing.status = Status::InProgress;
        t_doing.created = Some("2026-11-03".into());

        let doc = ProjectDoc {
            tasks: vec![t_blocked, t_todo, t_doing],
            ..ProjectDoc::default()
        };
        let today = date(2026, 11, 28);

        let by_status = Query::parse(&["sort:status"]).unwrap_or_else(|e| panic!("{e}"));
        let status_ids: Vec<&str> = next(&doc, &by_status, today)
            .iter()
            .map(|e| e.task.id.as_str())
            .collect();
        assert_eq!(status_ids, ["cccc", "bbbb", "aaaa"]);

        let by_created = Query::parse(&["sort:created"]).unwrap_or_else(|e| panic!("{e}"));
        let created_ids: Vec<&str> = next(&doc, &by_created, today)
            .iter()
            .map(|e| e.task.id.as_str())
            .collect();
        assert_eq!(created_ids, ["bbbb", "aaaa", "cccc"]);
    }
}
