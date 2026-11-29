//! Translates parsed CLI words into field edits applied to a [`Task`].

use crate::date::{Date, parse_day};
use crate::model::{Priority, Task};
use crate::named_date::NamedDate;
use crate::words::{Field, Word, is_valid_id, is_valid_project, lex, parse_word_priority};
use serde_yaml_ng::Value;
use std::collections::BTreeMap;

/// Which command is applying the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Add,
    Update,
}

/// A single-valued field change.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Change<T> {
    #[default]
    Keep,
    Set(T),
    Clear,
}

/// Structured field changes parsed from CLI words.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edits {
    pub description: Option<String>,
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,
    pub clear_tags: bool,
    pub project: Change<String>,
    pub due: Change<String>,
    pub wait: Change<String>,
    pub urgency: Change<serde_json::Number>,
    pub priority: Change<Priority>,
    pub add_depends: Vec<String>,
    pub remove_depends: Vec<String>,
    pub clear_depends: bool,
    pub sources: BTreeMap<&'static str, String>,
}

impl Edits {
    /// Parses CLI words into an [`Edits`] bundle for `target` as of `today`.
    ///
    /// # Errors
    ///
    /// Returns an error if any word is invalid for `target` or sets the same field twice.
    pub fn from_words<S: AsRef<str>>(words: &[S], target: Target, today: Date) -> Result<Self, String> {
        let mut edits = Self::default();
        edits.parse_words(words, target, today)?;
        Ok(edits)
    }

    /// Parses CLI words into `self`, checking against any fields already claimed via [`Self::claim`].
    ///
    /// # Errors
    ///
    /// Returns an error if any word is invalid for `target` or conflicts with an earlier claim.
    pub fn parse_words<S: AsRef<str>>(&mut self, words: &[S], target: Target, today: Date) -> Result<(), String> {
        let mut text_words: Vec<&str> = Vec::new();
        for raw_arg in words {
            let raw = raw_arg.as_ref();
            self.apply_word(raw, target, today, &mut text_words)?;
        }
        if !text_words.is_empty() {
            self.claim("description", "words")?;
            self.description = Some(text_words.join(" "));
        }
        Ok(())
    }

    fn apply_word<'a>(
        &mut self,
        raw: &'a str,
        target: Target,
        today: Date,
        text_words: &mut Vec<&'a str>,
    ) -> Result<(), String> {
        match lex(raw) {
            Word::Text(_) => text_words.push(raw),
            // On `add` these are description text; on `update` a stray one would silently rename the task.
            Word::Missing(_) | Word::Sort(_) | Word::Meta { .. } | Word::NearMiss(_) if target == Target::Add => {
                text_words.push(raw);
            }
            Word::Missing(_) | Word::Sort(_) => return Err(format!("'{raw}' only works in next")),
            Word::Meta { .. } | Word::NearMiss(_) => {
                return Err(format!(
                    "'{raw}' is not a valid word; quote it with -d to set the description"
                ));
            }
            Word::Tag(tag) => {
                self.check_tags_conflict(raw)?;
                self.add_tags.push(tag);
            }
            Word::Untag(tag) => {
                if target == Target::Add {
                    return Err(format!("{raw} removes a tag; add creates a new task"));
                }
                self.check_tags_conflict(raw)?;
                self.remove_tags.push(tag);
            }
            Word::UntagAll => {
                if target == Target::Add {
                    return Err("-+ clears the tags; add creates a new task".into());
                }
                self.check_tags_conflict(raw)?;
                self.clear_tags = true;
            }
            Word::Date(and) => {
                let Some(resolved) = and.resolve(today) else {
                    return Err(format!("{raw} only filters; use a date such as +EOW"));
                };
                self.claim("due", raw)?;
                self.due = Change::Set(resolved.to_string());
            }
            Word::NotDate(_) | Word::NotProject(_) => {
                return Err(format!("'{raw}' only works in next"));
            }
            Word::Project(proj) => {
                self.claim("project", raw)?;
                self.project = Change::Set(proj);
            }
            Word::Unproject => {
                if target == Target::Add {
                    return Err("-@ clears the project; add creates a new task".into());
                }
                self.claim("project", raw)?;
                self.project = Change::Clear;
            }
            Word::Urgency(_) => {
                let num = parse_urgency_number(&raw[1..])?;
                self.claim("urgency", raw)?;
                self.urgency = Change::Set(num);
            }
            Word::Depend(id) => self.add_depends.push(id),
            Word::Undepend(id) => {
                if target == Target::Add {
                    return Err(format!("{raw} removes a dependency; add creates a new task"));
                }
                self.remove_depends.push(id);
            }
            Word::UndependAll => {
                if target == Target::Add {
                    return Err("-: clears the dependencies; add creates a new task".into());
                }
                self.clear_depends = true;
            }
            Word::Set { field, value } => {
                self.apply_set(raw, field, value, target, today)?;
            }
        }
        Ok(())
    }

    fn check_tags_conflict(&self, source: &str) -> Result<(), String> {
        if let Some(prev) = self.sources.get("tags") {
            return Err(format!("tags set twice: {prev} and {source}"));
        }
        Ok(())
    }

    fn apply_set(&mut self, raw: &str, field: Field, value: String, target: Target, today: Date) -> Result<(), String> {
        if value.is_empty() {
            if target == Target::Add {
                return Err(format!("{raw} clears {}; add creates a new task", field.key()));
            }
            match field {
                Field::Project => {
                    self.claim("project", raw)?;
                    self.project = Change::Clear;
                }
                Field::Due => {
                    self.claim("due", raw)?;
                    self.due = Change::Clear;
                }
                Field::Wait => {
                    self.claim("wait", raw)?;
                    self.wait = Change::Clear;
                }
                Field::Urgency => {
                    self.claim("urgency", raw)?;
                    self.urgency = Change::Clear;
                }
                Field::Priority => {
                    self.claim("priority", raw)?;
                    self.priority = Change::Clear;
                }
                Field::Depends => self.clear_depends = true,
                Field::Tags => {}
            }
            return Ok(());
        }

        match field {
            Field::Project => {
                if !is_valid_project(&value) {
                    return Err(format!("invalid project '{value}'"));
                }
                self.claim("project", raw)?;
                self.project = Change::Set(value);
            }
            Field::Due => {
                let resolved = resolve_date_value(raw, &value, today)?;
                self.claim("due", raw)?;
                self.due = Change::Set(resolved);
            }
            Field::Wait => {
                let resolved = resolve_date_value(raw, &value, today)?;
                self.claim("wait", raw)?;
                self.wait = Change::Set(resolved);
            }
            Field::Urgency => {
                let num = parse_urgency_number(&value)?;
                self.claim("urgency", raw)?;
                self.urgency = Change::Set(num);
            }
            Field::Priority => {
                let prio = parse_word_priority(&value)
                    .ok_or_else(|| format!("invalid priority '{value}'. Valid values: low, medium, high, H, M, L"))?;
                self.claim("priority", raw)?;
                self.priority = Change::Set(prio);
            }
            Field::Depends => {
                for part in value.split(',') {
                    if let Some(id) = part.strip_prefix('-') {
                        if !is_valid_id(id) {
                            return Err(format!("invalid task ID '{id}'"));
                        }
                        if target == Target::Add {
                            return Err(format!("{raw} removes a dependency; add creates a new task"));
                        }
                        self.remove_depends.push(id.to_string());
                    } else {
                        if !is_valid_id(part) {
                            return Err(format!("invalid task ID '{part}'"));
                        }
                        self.add_depends.push(part.to_string());
                    }
                }
            }
            Field::Tags => {}
        }
        Ok(())
    }

    /// Applies these edits in place to `task`.
    pub fn apply(&self, task: &mut Task) {
        if let Some(ref desc) = self.description {
            task.description.clone_from(desc);
        }

        if self.clear_tags {
            task.tags.clear();
        }
        if !self.remove_tags.is_empty() {
            task.tags.retain(|t| !self.remove_tags.contains(t));
        }
        for tag in &self.add_tags {
            if !task.tags.contains(tag) {
                task.tags.push(tag.clone());
            }
        }

        match &self.project {
            Change::Keep => {}
            Change::Set(p) => {
                task.extra.insert("project".into(), Value::String(p.clone()));
            }
            Change::Clear => {
                task.extra.remove("project");
            }
        }

        match &self.due {
            Change::Keep => {}
            Change::Set(d) => task.due = Some(d.clone()),
            Change::Clear => task.due = None,
        }

        match &self.wait {
            Change::Keep => {}
            Change::Set(w) => {
                task.extra.insert("wait".into(), Value::String(w.clone()));
            }
            Change::Clear => {
                task.extra.remove("wait");
            }
        }

        match &self.urgency {
            Change::Keep => {}
            Change::Set(n) => {
                task.meta.insert("urgency".into(), serde_json::Value::Number(n.clone()));
            }
            Change::Clear => {
                task.meta.remove("urgency");
            }
        }

        match self.priority {
            Change::Keep => {}
            Change::Set(p) => task.priority = Some(p),
            Change::Clear => task.priority = None,
        }

        // Removing from a list the task never had is a no-op: no `depends: []` appears.
        let touches = self.clear_depends || !self.remove_depends.is_empty() || !self.add_depends.is_empty();
        if touches && (task.extra.contains_key("depends") || !self.add_depends.is_empty()) {
            let mut deps: Vec<String> = if self.clear_depends {
                Vec::new()
            } else {
                task.extra
                    .get("depends")
                    .and_then(Value::as_sequence)
                    .map(|seq| seq.iter().filter_map(Value::as_str).map(ToOwned::to_owned).collect())
                    .unwrap_or_default()
            };
            if !self.remove_depends.is_empty() {
                deps.retain(|d| !self.remove_depends.contains(d));
            }
            for id in &self.add_depends {
                if !deps.contains(id) {
                    deps.push(id.clone());
                }
            }
            task.extra.insert(
                "depends".into(),
                Value::Sequence(deps.into_iter().map(Value::String).collect()),
            );
        }
    }

    /// Returns the first extra field (`"project"`, `"depends"`, `"wait"`) that this edit sets or adds to.
    #[must_use]
    pub fn writes_extra(&self) -> Option<&'static str> {
        if matches!(self.project, Change::Set(_)) {
            return Some("project");
        }
        if !self.add_depends.is_empty() {
            return Some("depends");
        }
        if matches!(self.wait, Change::Set(_)) {
            return Some("wait");
        }
        None
    }

    /// Registers `source` as the setter for `field`, erroring if `field` was already claimed.
    ///
    /// # Errors
    ///
    /// Returns `<field> set twice: <prev> and <source>` if `field` was already claimed.
    pub fn claim(&mut self, field: &'static str, source: &str) -> Result<(), String> {
        if let Some(prev) = self.sources.get(field) {
            return Err(format!("{field} set twice: {prev} and {source}"));
        }
        self.sources.insert(field, source.to_string());
        Ok(())
    }
}

fn resolve_date_value(raw: &str, value: &str, today: Date) -> Result<String, String> {
    if let Some(and) = NamedDate::parse_lower(value) {
        let Some(d) = and.resolve(today) else {
            return Err(format!("{raw} only filters; use a date such as +EOW"));
        };
        return Ok(d.to_string());
    }
    // Only the canonical spelling: jiff also parses `20261201` and `2026-12-01T10:00`, which would be stored raw.
    if parse_day(value).is_some_and(|day| day.to_string() == value) {
        return Ok(value.to_string());
    }
    Err(format!(
        "invalid date '{value}'. Use YYYY-MM-DD, YYYY-MM-DD HH:MM, or a named date such as eom"
    ))
}

fn parse_urgency_number(s: &str) -> Result<serde_json::Number, String> {
    if !s.contains('.') {
        if let Ok(u) = s.parse::<u64>() {
            return Ok(serde_json::Number::from(u));
        }
        if let Ok(i) = s.parse::<i64>() {
            return Ok(serde_json::Number::from(i));
        }
    }
    s.parse::<f64>()
        .ok()
        .and_then(serde_json::Number::from_f64)
        .ok_or_else(|| "urgency must be a number".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    use serde_yaml_ng::Value;

    #[test]
    fn builds_edits_from_words() {
        let today = date(2026, 11, 28);
        let edits = Edits::from_words(
            &[
                "Fix",
                "login",
                "+bug",
                "@acme.web",
                "+EOW",
                "%16",
                ":gLIS",
                "C++",
                "3:1",
                "https://x.y",
            ],
            Target::Add,
            today,
        )
        .unwrap_or_else(|e| panic!("unexpected error: {e}"));

        assert_eq!(edits.description.as_deref(), Some("Fix login C++ 3:1 https://x.y"));
        assert_eq!(edits.add_tags, ["bug"]);
        assert_eq!(edits.project, Change::Set("acme.web".into()));
        assert_eq!(edits.due, Change::Set("2026-11-29".into()));
        assert_eq!(edits.urgency, Change::Set(serde_json::Number::from(16)));
        assert_eq!(edits.add_depends, ["gLIS"]);

        let float_edits = Edits::from_words(&["Task", "%18.9"], Target::Add, today).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            float_edits.urgency,
            Change::Set(serde_json::Number::from_f64(18.9).unwrap_or_else(|| panic!("valid f64")))
        );
    }

    #[test]
    fn due_and_wait_values() {
        let today = date(2026, 11, 28);

        let due_date =
            Edits::from_words(&["Task", "due:2026-12-01"], Target::Add, today).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(due_date.due, Change::Set("2026-12-01".into()));

        let wait_mon = Edits::from_words(&["Task", "wait:mon"], Target::Add, today).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(wait_mon.wait, Change::Set("2026-11-30".into()));

        let clear_due = Edits::from_words(&["due:"], Target::Update, today).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(clear_due.due, Change::Clear);

        assert_eq!(
            Edits::from_words(&["due:friday"], Target::Update, today),
            Err("invalid date 'friday'. Use YYYY-MM-DD, YYYY-MM-DD HH:MM, or a named date such as eom".into())
        );
        for odd in ["20261201", "2026-12-01T10:00", "+002026-12-01"] {
            assert_eq!(
                Edits::from_words(&[format!("due:{odd}")], Target::Update, today),
                Err(format!(
                    "invalid date '{odd}'. Use YYYY-MM-DD, YYYY-MM-DD HH:MM, or a named date such as eom"
                ))
            );
        }
    }

    #[test]
    fn removing_absent_dependencies_adds_no_key() {
        let today = date(2026, 11, 28);
        for words in [["-:x1Y2"], ["-:"], ["depends:-x1Y2"]] {
            let mut task = Task::new("aaaa", "Task");
            Edits::from_words(&words, Target::Update, today)
                .unwrap_or_else(|e| panic!("{e}"))
                .apply(&mut task);
            assert!(!task.extra.contains_key("depends"), "{words:?} added a depends key");
        }
    }

    #[test]
    fn errors() {
        let today = date(2026, 11, 28);

        assert_eq!(
            Edits::from_words(&["-+bug"], Target::Add, today),
            Err("-+bug removes a tag; add creates a new task".into())
        );
        assert_eq!(
            Edits::from_words(&["-+"], Target::Add, today),
            Err("-+ clears the tags; add creates a new task".into())
        );
        assert_eq!(
            Edits::from_words(&["-@"], Target::Add, today),
            Err("-@ clears the project; add creates a new task".into())
        );
        assert_eq!(
            Edits::from_words(&["-:gLIS"], Target::Add, today),
            Err("-:gLIS removes a dependency; add creates a new task".into())
        );
        assert_eq!(
            Edits::from_words(&["-:"], Target::Add, today),
            Err("-: clears the dependencies; add creates a new task".into())
        );
        assert_eq!(
            Edits::from_words(&["due:"], Target::Add, today),
            Err("due: clears due; add creates a new task".into())
        );
        assert_eq!(
            Edits::from_words(&["depends:-gLIS"], Target::Add, today),
            Err("depends:-gLIS removes a dependency; add creates a new task".into())
        );

        for target in [Target::Add, Target::Update] {
            assert_eq!(
                Edits::from_words(&["+WEEK"], target, today),
                Err("+WEEK only filters; use a date such as +EOW".into())
            );
            assert_eq!(
                Edits::from_words(&["+OVERDUE"], target, today),
                Err("+OVERDUE only filters; use a date such as +EOW".into())
            );
            assert_eq!(
                Edits::from_words(&["+EOM", "+TODAY"], target, today),
                Err("due set twice: +EOM and +TODAY".into())
            );
            assert_eq!(
                Edits::from_words(&["urgency:abc"], target, today),
                Err("urgency must be a number".into())
            );
            assert_eq!(
                Edits::from_words(&["-+EOM"], target, today),
                Err("'-+EOM' only works in next".into())
            );
            assert_eq!(
                Edits::from_words(&["-@p"], target, today),
                Err("'-@p' only works in next".into())
            );
        }

        let text_edits =
            Edits::from_words(&["no:due", "sort:x", "effort:S"], Target::Add, today).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(text_edits.description.as_deref(), Some("no:due sort:x effort:S"));
        for next_only in ["no:due", "sort:x"] {
            assert_eq!(
                Edits::from_words(&[next_only], Target::Update, today),
                Err(format!("'{next_only}' only works in next"))
            );
        }

        for miss in ["%abc", "@a..b", ":x", "effort:S", "no:bogus"] {
            assert_eq!(
                Edits::from_words(&[miss], Target::Update, today),
                Err(format!(
                    "'{miss}' is not a valid word; quote it with -d to set the description"
                ))
            );
        }
    }

    #[test]
    fn apply_writes_fields() {
        let today = date(2026, 11, 28);
        let mut task = Task::new("aaaa", "Original");
        task.tags = vec!["a".into(), "b".into()];
        task.priority = Some(Priority::High);
        task.extra
            .insert("depends".into(), Value::Sequence(vec![Value::String("x1Y2".into())]));
        task.extra.insert("project".into(), Value::String("p".into()));
        task.extra.insert("keep_me".into(), Value::String("intact".into()));
        task.meta.insert("urgency".into(), serde_json::json!(3));

        let edits = Edits::from_words(
            &["-+a", "+c", "+b", "-:x1Y2", ":gLIS", "-@", "%5", "wait:eom"],
            Target::Update,
            today,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        edits.apply(&mut task);

        assert_eq!(task.description, "Original");
        assert_eq!(task.tags, ["b", "c"]);
        assert_eq!(
            task.extra.get("depends"),
            Some(&Value::Sequence(vec![Value::String("gLIS".into())]))
        );
        assert!(!task.extra.contains_key("project"));
        assert_eq!(task.meta.get("urgency"), Some(&serde_json::json!(5)));
        assert_eq!(task.extra.get("wait"), Some(&Value::String("2026-11-30".into())));
        assert_eq!(task.extra.get("keep_me"), Some(&Value::String("intact".into())));

        let clear_edits = Edits::from_words(&["-:", "urgency:", "priority:"], Target::Update, today)
            .unwrap_or_else(|e| panic!("{e}"));
        clear_edits.apply(&mut task);

        assert_eq!(task.extra.get("depends"), Some(&Value::Sequence(vec![])));
        assert!(!task.meta.contains_key("urgency"));
        assert_eq!(task.priority, None);
        assert_eq!(task.extra.get("keep_me"), Some(&Value::String("intact".into())));
    }
}
