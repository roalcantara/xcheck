//! Sort specification parsing and task ordering for `xc next`.

use crate::date::parse_day;
use crate::model::{Priority, Status};
use crate::next::Entry;
use crate::query::task_project;
use std::cmp::Ordering;

/// Field name usable in `sort:<spec>` or `--sort <spec>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    Due,
    Urgency,
    Priority,
    Project,
    Id,
    Status,
    Created,
}

/// One sort criterion: a field and its direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortKey {
    pub field: SortField,
    pub descending: bool,
}

/// Parses a comma-separated sort specification such as `due+,urgency-`.
///
/// # Errors
///
/// Returns an error if any key is empty or not one of the supported fields.
pub fn parse_sort(spec: &str) -> Result<Vec<SortKey>, String> {
    let mut keys = Vec::new();
    for token in spec.split(',') {
        let (name, explicit_dir) = if let Some(base) = token.strip_suffix('+') {
            (base, Some(false))
        } else if let Some(base) = token.strip_suffix('-') {
            (base, Some(true))
        } else {
            (token, None)
        };
        let (field, default_desc) = match name {
            "due" => (SortField::Due, false),
            "urgency" => (SortField::Urgency, true),
            "priority" => (SortField::Priority, true),
            "project" => (SortField::Project, false),
            "id" => (SortField::Id, false),
            "status" => (SortField::Status, false),
            "created" => (SortField::Created, false),
            _ => {
                return Err(format!(
                    "unknown sort key '{token}' (use due, urgency, priority, project, id, status, created)"
                ));
            }
        };
        keys.push(SortKey {
            field,
            descending: explicit_dir.unwrap_or(default_desc),
        });
    }
    Ok(keys)
}

/// Compares two `next` entries according to `keys`, keeping missing values last and breaking ties by ID ascending.
#[must_use]
pub fn compare_entries(a: &Entry<'_>, b: &Entry<'_>, keys: &[SortKey]) -> Ordering {
    for key in keys {
        let ord = compare_key(a, b, *key);
        if ord != Ordering::Equal {
            return ord;
        }
    }
    a.task.id.cmp(&b.task.id)
}

fn compare_key(a: &Entry<'_>, b: &Entry<'_>, key: SortKey) -> Ordering {
    match key.field {
        SortField::Due => compare_opt(
            a.task.due.as_deref().and_then(parse_day),
            b.task.due.as_deref().and_then(parse_day),
            key.descending,
            Ord::cmp,
        ),
        SortField::Urgency => compare_opt(a.urgency, b.urgency, key.descending, f64::total_cmp),
        SortField::Priority => compare_opt(
            a.task.priority.map(priority_asc_rank),
            b.task.priority.map(priority_asc_rank),
            key.descending,
            Ord::cmp,
        ),
        SortField::Project => compare_opt(task_project(a.task), task_project(b.task), key.descending, Ord::cmp),
        SortField::Id => {
            let ord = a.task.id.cmp(&b.task.id);
            if key.descending { ord.reverse() } else { ord }
        }
        SortField::Status => {
            let ord = status_asc_rank(a.task.status).cmp(&status_asc_rank(b.task.status));
            if key.descending { ord.reverse() } else { ord }
        }
        SortField::Created => compare_opt(
            a.task.created.as_deref().filter(|s| !s.is_empty()),
            b.task.created.as_deref().filter(|s| !s.is_empty()),
            key.descending,
            Ord::cmp,
        ),
    }
}

fn compare_opt<T>(a: Option<T>, b: Option<T>, descending: bool, cmp: impl Fn(&T, &T) -> Ordering) -> Ordering {
    match (a, b) {
        (Some(lhs), Some(rhs)) => {
            let ord = cmp(&lhs, &rhs);
            if descending { ord.reverse() } else { ord }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn priority_asc_rank(priority: Priority) -> u8 {
    match priority {
        Priority::Low => 0,
        Priority::Medium => 1,
        Priority::High => 2,
    }
}

fn status_asc_rank(status: Status) -> u8 {
    match status {
        Status::InProgress => 0,
        Status::Todo => 1,
        Status::Blocked => 2,
        Status::Done => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sort_specs_and_defaults() {
        assert_eq!(
            parse_sort("due+,urgency-"),
            Ok(vec![
                SortKey {
                    field: SortField::Due,
                    descending: false
                },
                SortKey {
                    field: SortField::Urgency,
                    descending: true
                },
            ])
        );
        assert_eq!(
            parse_sort("due"),
            Ok(vec![SortKey {
                field: SortField::Due,
                descending: false
            }])
        );
        assert_eq!(
            parse_sort("urgency"),
            Ok(vec![SortKey {
                field: SortField::Urgency,
                descending: true
            }])
        );
        assert_eq!(
            parse_sort("priority"),
            Ok(vec![SortKey {
                field: SortField::Priority,
                descending: true
            }])
        );
    }

    #[test]
    fn rejects_unknown_or_empty_sort_keys() {
        assert_eq!(
            parse_sort("foo"),
            Err("unknown sort key 'foo' (use due, urgency, priority, project, id, status, created)".into())
        );
        assert_eq!(
            parse_sort(""),
            Err("unknown sort key '' (use due, urgency, priority, project, id, status, created)".into())
        );
    }
}
