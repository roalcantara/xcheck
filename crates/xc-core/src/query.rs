//! Filter-word parsing and matching for `xc next`.

use crate::date::{Date, parse_day};
use crate::model::Task;
use crate::named_date::NamedDate;
use crate::sort::{SortKey, parse_sort};
use crate::words::{Field, Word, is_valid_id, lex, parse_word_priority};
use std::collections::BTreeMap;
use std::ops::Range;

/// Parsed filter query for `xc next`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Query {
    pub words: Vec<String>,
    pub projects: Vec<String>,
    pub tags: Vec<String>,
    pub due_tags: Vec<NamedDate>,
    pub not_tags: Vec<String>,
    pub not_projects: Vec<String>,
    pub not_due: Vec<NamedDate>,
    pub missing: Vec<Field>,
    pub field_filters: Vec<(Field, String)>,
    pub meta: BTreeMap<String, Vec<String>>,
    pub sort: Vec<SortKey>,
}

/// Returns the task's own `project` extra field, if present and a string.
#[must_use]
pub fn task_project(task: &Task) -> Option<&str> {
    task.extra.get("project").and_then(serde_yaml_ng::Value::as_str)
}

impl Query {
    /// Parses CLI filter words into structured query clauses.
    ///
    /// # Errors
    ///
    /// Returns an error if a known field filter (`due:`, `wait:`, `priority:`, `urgency:`,
    /// `depends:`, `project:`) or `sort:` has an invalid value, or if `sort:` is set twice.
    pub fn parse<S: AsRef<str>>(words: &[S]) -> Result<Self, String> {
        Self::parse_with_sort(words, None)
    }

    /// Parses CLI filter words together with an optional `--sort` flag value.
    ///
    /// # Errors
    ///
    /// Returns an error if a field filter or sort specification is invalid, or if sort is set twice.
    pub fn parse_with_sort<S: AsRef<str>>(words: &[S], flag_sort: Option<&str>) -> Result<Self, String> {
        let mut query = Self::default();
        let mut pending_sort: Option<(String, String)> = flag_sort.map(|s| ("--sort".to_owned(), s.to_owned()));
        for raw in words {
            let word = raw.as_ref();
            match lex(word) {
                Word::Project(project) => query.projects.push(project),
                Word::Tag(tag) => query.tags.push(tag),
                Word::Date(date) => {
                    if !query.due_tags.contains(&date) {
                        query.due_tags.push(date);
                    }
                }
                Word::Untag(tag) => query.not_tags.push(tag),
                Word::NotProject(project) => query.not_projects.push(project),
                Word::NotDate(date) => {
                    if !query.not_due.contains(&date) {
                        query.not_due.push(date);
                    }
                }
                Word::Missing(field) => {
                    if !query.missing.contains(&field) {
                        query.missing.push(field);
                    }
                }
                Word::Sort(spec) => {
                    if let Some((prev, _)) = &pending_sort {
                        return Err(format!("sort set twice: {prev} and {word}"));
                    }
                    pending_sort = Some((word.to_owned(), spec));
                }
                Word::Set { field, value } => {
                    validate_field_filter(field, &value)?;
                    query.field_filters.push((field, value));
                }
                Word::Meta { key, value } => {
                    query.meta.entry(key).or_default().push(value);
                }
                Word::Text(text) => query.words.push(text),
                Word::NearMiss(_)
                | Word::UntagAll
                | Word::Unproject
                | Word::Urgency(_)
                | Word::Depend(_)
                | Word::Undepend(_)
                | Word::UndependAll => push_legacy(&mut query, word),
            }
        }
        if let Some((_, spec)) = pending_sort {
            query.sort = parse_sort(&spec)?;
        }
        Ok(query)
    }

    /// Returns whether `task` satisfies every clause in this query as of `today`.
    #[must_use]
    pub fn matches(&self, task: &Task, today: Date) -> bool {
        self.matches_words(&task.description)
            && self.matches_projects(task)
            && self.matches_tags(task)
            && self.matches_due(task, today)
            && self.matches_exclusions(task, today)
            && self.matches_missing(task)
            && self.matches_field_filters(task, today)
            && self.matches_meta(task)
    }

    /// Finds byte ranges in `text` matching any plain search word, ignoring case.
    #[must_use]
    pub fn search_spans(&self, text: &str) -> Vec<Range<usize>> {
        if self.words.is_empty() || text.is_empty() {
            return Vec::new();
        }

        let mut lower = String::with_capacity(text.len());
        let mut byte_map: Vec<(usize, usize)> = Vec::with_capacity(text.len());
        for (orig_start, ch) in text.char_indices() {
            let orig_end = orig_start + ch.len_utf8();
            for lower_ch in ch.to_lowercase() {
                let mut buf = [0u8; 4];
                let encoded = lower_ch.encode_utf8(&mut buf);
                lower.push_str(encoded);
                for _ in 0..encoded.len() {
                    byte_map.push((orig_start, orig_end));
                }
            }
        }

        let mut spans: Vec<Range<usize>> = Vec::new();
        for word in &self.words {
            if word.is_empty() {
                continue;
            }
            let needle = word.to_lowercase();
            if needle.is_empty() {
                continue;
            }
            for (start, matched) in lower.match_indices(&needle) {
                let end_idx = start + matched.len() - 1;
                if let (Some(&(orig_start, _)), Some(&(_, orig_end))) = (byte_map.get(start), byte_map.get(end_idx)) {
                    spans.push(orig_start..orig_end);
                }
            }
        }

        spans.sort_unstable_by_key(|r| (r.start, r.end));
        let mut merged: Vec<Range<usize>> = Vec::with_capacity(spans.len());
        for span in spans {
            if let Some(last) = merged.last_mut()
                && span.start <= last.end
            {
                if span.end > last.end {
                    last.end = span.end;
                }
            } else {
                merged.push(span);
            }
        }
        merged
    }

    fn matches_words(&self, description: &str) -> bool {
        if self.words.is_empty() {
            return true;
        }
        let lower = description.to_lowercase();
        self.words.iter().all(|w| lower.contains(&w.to_lowercase()))
    }

    fn matches_projects(&self, task: &Task) -> bool {
        if self.projects.is_empty() {
            return true;
        }
        let Some(proj) = task_project(task) else {
            return false;
        };
        self.projects.iter().any(|p| project_matches(proj, p))
    }

    fn matches_tags(&self, task: &Task) -> bool {
        self.tags
            .iter()
            .all(|tag| !tag.is_empty() && task.tags.iter().any(|t| t == tag))
    }

    fn matches_due(&self, task: &Task, today: Date) -> bool {
        if self.due_tags.is_empty() {
            return true;
        }
        let Some(due_date) = task.due.as_deref().and_then(parse_day) else {
            return false;
        };
        self.due_tags.iter().any(|tag| tag.matches(due_date, today))
    }

    fn matches_exclusions(&self, task: &Task, today: Date) -> bool {
        let tags_ok = self.not_tags.iter().all(|tag| !task.tags.iter().any(|t| t == tag));
        let proj_ok = task_project(task).is_none_or(|proj| self.not_projects.iter().all(|p| !project_matches(proj, p)));
        let due_ok = task
            .due
            .as_deref()
            .and_then(parse_day)
            .is_none_or(|due| self.not_due.iter().all(|and| !and.matches(due, today)));
        tags_ok && proj_ok && due_ok
    }

    fn matches_missing(&self, task: &Task) -> bool {
        self.missing.iter().all(|field| match field {
            Field::Due => task.due.as_deref().is_none_or(|s| s.trim().is_empty()),
            Field::Project => task_project(task).is_none_or(str::is_empty),
            Field::Tags => task.tags.is_empty(),
            Field::Wait => task
                .extra
                .get("wait")
                .and_then(serde_yaml_ng::Value::as_str)
                .is_none_or(|s| s.trim().is_empty()),
            Field::Urgency => task
                .meta
                .get("urgency")
                .and_then(serde_json::Value::as_f64)
                .is_none_or(f64::is_nan),
            Field::Depends => task
                .extra
                .get("depends")
                .and_then(serde_yaml_ng::Value::as_sequence)
                .is_none_or(Vec::is_empty),
            Field::Priority => task.priority.is_none(),
        })
    }

    fn matches_field_filters(&self, task: &Task, today: Date) -> bool {
        self.field_filters.iter().all(|(field, value)| match field {
            Field::Due => task
                .due
                .as_deref()
                .and_then(parse_day)
                .is_some_and(|d| matches_date_value(d, value, today)),
            Field::Wait => task
                .extra
                .get("wait")
                .and_then(serde_yaml_ng::Value::as_str)
                .and_then(parse_day)
                .is_some_and(|d| matches_date_value(d, value, today)),
            Field::Project => task_project(task).is_some_and(|proj| project_matches(proj, value)),
            Field::Depends => task
                .extra
                .get("depends")
                .and_then(serde_yaml_ng::Value::as_sequence)
                .is_some_and(|deps| {
                    value.split(',').all(|id| {
                        deps.iter()
                            .filter_map(serde_yaml_ng::Value::as_str)
                            .any(|dep| dep == id)
                    })
                }),
            Field::Urgency => value
                .parse::<f64>()
                .ok()
                .zip(task.meta.get("urgency").and_then(serde_json::Value::as_f64))
                .is_some_and(|(target, actual)| actual.total_cmp(&target).is_eq()),
            Field::Priority => parse_word_priority(value).is_some_and(|p| task.priority == Some(p)),
            Field::Tags => true,
        })
    }

    fn matches_meta(&self, task: &Task) -> bool {
        self.meta.iter().all(|(key, values)| {
            if key.is_empty() {
                return false;
            }
            let Some(val) = task.meta.get(key) else {
                return false;
            };
            values
                .iter()
                .any(|target| !target.is_empty() && meta_value_matches(val, target))
        })
    }
}

fn push_legacy(query: &mut Query, word: &str) {
    if let Some(project) = word.strip_prefix('@') {
        query.projects.push(project.to_owned());
    } else if let Some(tag) = word.strip_prefix('+') {
        query.tags.push(tag.to_owned());
    } else if let Some((key, value)) = word.split_once(':') {
        query.meta.entry(key.to_owned()).or_default().push(value.to_owned());
    } else {
        query.words.push(word.to_owned());
    }
}

fn validate_field_filter(field: Field, value: &str) -> Result<(), String> {
    match field {
        Field::Due | Field::Wait => {
            if NamedDate::parse_lower(value).is_some() || parse_day(value).is_some() {
                Ok(())
            } else {
                Err(format!(
                    "invalid date '{value}'. Use YYYY-MM-DD, YYYY-MM-DD HH:MM, or a named date such as eom"
                ))
            }
        }
        Field::Priority => {
            if parse_word_priority(value).is_some() {
                Ok(())
            } else {
                Err(format!(
                    "invalid priority '{value}'. Valid values: low, medium, high, H, M, L"
                ))
            }
        }
        Field::Urgency => {
            if value.parse::<f64>().is_ok_and(f64::is_finite) {
                Ok(())
            } else {
                Err("urgency must be a number".into())
            }
        }
        Field::Depends => {
            if value.is_empty() {
                return Err("invalid task ID ''".into());
            }
            for part in value.split(',') {
                if part.starts_with('-') {
                    return Err("depends:-ID only works on update".into());
                }
                if !is_valid_id(part) {
                    return Err(format!("invalid task ID '{part}'"));
                }
            }
            Ok(())
        }
        Field::Project => {
            if value.is_empty() {
                Err("project cannot be empty".into())
            } else {
                Ok(())
            }
        }
        Field::Tags => Ok(()),
    }
}

fn project_matches(proj: &str, filter: &str) -> bool {
    !filter.is_empty() && (proj == filter || proj.strip_prefix(filter).is_some_and(|r| r.starts_with('.')))
}

fn matches_date_value(task_date: Date, value: &str, today: Date) -> bool {
    if let Some(named) = NamedDate::parse_lower(value) {
        return named.matches(task_date, today);
    }
    parse_day(value).is_some_and(|target| task_date == target)
}

fn meta_value_matches(value: &serde_json::Value, target: &str) -> bool {
    match value {
        serde_json::Value::Array(items) => items.iter().any(|item| scalar_matches(item, target)),
        other => scalar_matches(other, target),
    }
}

fn scalar_matches(value: &serde_json::Value, target: &str) -> bool {
    match value {
        serde_json::Value::String(s) => s == target,
        serde_json::Value::Number(n) => n.to_string() == target,
        serde_json::Value::Bool(b) => (if *b { "true" } else { "false" }) == target,
        serde_json::Value::Null | serde_json::Value::Array(_) | serde_json::Value::Object(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Priority;
    use crate::named_date::NamedDate;
    use jiff::civil::date;

    fn sample_task() -> Task {
        Task::new("aaaa", "Sample")
    }

    #[test]
    fn named_dates_filter_due() {
        let today = date(2026, 11, 28);
        let q = Query::parse(&["+EOM"]).unwrap_or_else(|e| panic!("unexpected error: {e}"));
        assert_eq!(q.due_tags, [NamedDate::Eom]);

        let mut inside = sample_task();
        inside.due = Some("2026-11-30 10:00".into());
        assert!(q.matches(&inside, today));

        let mut outside = sample_task();
        outside.due = Some("2026-12-01".into());
        assert!(!q.matches(&outside, today));
    }

    #[test]
    fn field_filters_match_fields() {
        let today = date(2026, 11, 28);

        let q_due = Query::parse(&["due:2026-11-30"]).unwrap_or_else(|e| panic!("{e}"));
        let mut t = sample_task();
        t.due = Some("2026-11-30 09:00".into());
        assert!(q_due.matches(&t, today));
        t.due = Some("2026-12-01".into());
        assert!(!q_due.matches(&t, today));

        let q_due_eom = Query::parse(&["due:eom"]).unwrap_or_else(|e| panic!("{e}"));
        t.due = Some("2026-11-30 10:00".into());
        assert!(q_due_eom.matches(&t, today));
        t.due = Some("2026-12-01".into());
        assert!(!q_due_eom.matches(&t, today));

        let q_proj = Query::parse(&["project:acme"]).unwrap_or_else(|e| panic!("{e}"));
        let mut t = sample_task();
        t.extra
            .insert("project".into(), serde_yaml_ng::Value::String("acme.web".into()));
        assert!(q_proj.matches(&t, today));

        let q_dep = Query::parse(&["depends:gLIS"]).unwrap_or_else(|e| panic!("{e}"));
        let mut t = sample_task();
        t.extra.insert(
            "depends".into(),
            serde_yaml_ng::Value::Sequence(vec![serde_yaml_ng::Value::String("gLIS".into())]),
        );
        assert!(q_dep.matches(&t, today));

        let q_urg = Query::parse(&["urgency:16"]).unwrap_or_else(|e| panic!("{e}"));
        let mut t = sample_task();
        t.meta.insert("urgency".into(), serde_json::json!(16));
        assert!(q_urg.matches(&t, today));
        t.meta.insert("urgency".into(), serde_json::json!(16.5));
        assert!(!q_urg.matches(&t, today));

        let q_prio_short = Query::parse(&["priority:H"]).unwrap_or_else(|e| panic!("{e}"));
        let q_prio_long = Query::parse(&["priority:high"]).unwrap_or_else(|e| panic!("{e}"));
        let mut t = sample_task();
        t.priority = Some(Priority::High);
        assert!(q_prio_short.matches(&t, today));
        assert!(q_prio_long.matches(&t, today));
        t.priority = Some(Priority::Low);
        assert!(!q_prio_short.matches(&t, today));

        let q_wait = Query::parse(&["wait:2026-12-01"]).unwrap_or_else(|e| panic!("{e}"));
        let mut t = sample_task();
        t.extra
            .insert("wait".into(), serde_yaml_ng::Value::String("2026-12-01".into()));
        assert!(q_wait.matches(&t, today));
    }

    #[test]
    fn field_filter_errors() {
        assert_eq!(
            Query::parse(&["depends:-gLIS"]),
            Err("depends:-ID only works on update".into())
        );
        assert_eq!(
            Query::parse(&["due:friday"]),
            Err("invalid date 'friday'. Use YYYY-MM-DD, YYYY-MM-DD HH:MM, or a named date such as eom".into())
        );
        assert_eq!(
            Query::parse(&["priority:urgent"]),
            Err("invalid priority 'urgent'. Valid values: low, medium, high, H, M, L".into())
        );
        assert_eq!(Query::parse(&["urgency:abc"]), Err("urgency must be a number".into()));
    }

    #[test]
    fn lenient_legacy_words() {
        let q = Query::parse(&["+C++", "@a/b", ":x", "-+"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(q.tags, ["C++"]);
        assert_eq!(q.projects, ["a/b"]);
        assert_eq!(q.meta.get("").map(Vec::as_slice), Some(["x".to_string()].as_slice()));
        assert_eq!(q.words, ["-+"]);
    }

    #[test]
    fn exclusions_and_missing_fields() {
        let today = date(2026, 11, 28);

        // -+bug excludes any task tagged bug
        let q_not_tag = Query::parse(&["-+bug"]).unwrap_or_else(|e| panic!("{e}"));
        let mut with_bug = sample_task();
        with_bug.tags = vec!["bug".into()];
        let without_bug = sample_task();
        assert!(!q_not_tag.matches(&with_bug, today));
        assert!(q_not_tag.matches(&without_bug, today));

        // -@acme excludes acme and acme.web, keeps acmey and no-project
        let q_not_proj = Query::parse(&["-@acme"]).unwrap_or_else(|e| panic!("{e}"));
        let mut p_exact = sample_task();
        p_exact
            .extra
            .insert("project".into(), serde_yaml_ng::Value::String("acme".into()));
        let mut p_sub = sample_task();
        p_sub
            .extra
            .insert("project".into(), serde_yaml_ng::Value::String("acme.web".into()));
        let mut p_other = sample_task();
        p_other
            .extra
            .insert("project".into(), serde_yaml_ng::Value::String("acmey".into()));
        let p_none = sample_task();
        assert!(!q_not_proj.matches(&p_exact, today));
        assert!(!q_not_proj.matches(&p_sub, today));
        assert!(q_not_proj.matches(&p_other, today));
        assert!(q_not_proj.matches(&p_none, today));

        // -+TODAY keeps tasks with no due and drops tasks due today
        let q_not_today = Query::parse(&["-+TODAY"]).unwrap_or_else(|e| panic!("{e}"));
        let mut due_today = sample_task();
        due_today.due = Some("2026-11-28".into());
        let no_due = sample_task();
        assert!(!q_not_today.matches(&due_today, today));
        assert!(q_not_today.matches(&no_due, today));

        // no:<field> for all 7 fields
        let mut full = sample_task();
        full.due = Some("2026-12-01".into());
        full.extra
            .insert("project".into(), serde_yaml_ng::Value::String("acme".into()));
        full.tags = vec!["a".into()];
        full.extra
            .insert("wait".into(), serde_yaml_ng::Value::String("2026-11-01".into()));
        full.meta.insert("urgency".into(), serde_json::json!(5));
        full.extra.insert(
            "depends".into(),
            serde_yaml_ng::Value::Sequence(vec![serde_yaml_ng::Value::String("bbbb".into())]),
        );
        full.priority = Some(Priority::High);

        let empty = sample_task();
        let mut empty_deps = sample_task();
        empty_deps
            .extra
            .insert("depends".into(), serde_yaml_ng::Value::Sequence(vec![]));

        for word in [
            "no:due",
            "no:project",
            "no:tags",
            "no:wait",
            "no:urgency",
            "no:depends",
            "no:priority",
        ] {
            let q = Query::parse(&[word]).unwrap_or_else(|e| panic!("{e}"));
            assert!(q.matches(&empty, today), "{word} should match empty task");
            assert!(!q.matches(&full, today), "{word} should reject populated task");
        }
        let q_no_dep = Query::parse(&["no:depends"]).unwrap_or_else(|e| panic!("{e}"));
        assert!(q_no_dep.matches(&empty_deps, today));

        // Combined: @acme -+bug no:due
        let q_combo = Query::parse(&["@acme", "-+bug", "no:due"]).unwrap_or_else(|e| panic!("{e}"));
        assert!(q_combo.matches(&p_sub, today));
        let mut p_sub_bug = p_sub.clone();
        p_sub_bug.tags = vec!["bug".into()];
        assert!(!q_combo.matches(&p_sub_bug, today));
        let mut p_sub_due = p_sub;
        p_sub_due.due = Some("2026-12-01".into());
        assert!(!q_combo.matches(&p_sub_due, today));
    }
}
