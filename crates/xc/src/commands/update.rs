//! `xc update`: change a task's fields.

use super::annotation;
use super::prelude::*;
use super::{not_found, parse_priority_arg, parse_status, parse_tags};
use std::collections::HashSet;
use xc_core::date::Date;
use xc_core::edit::{Edits, Target};
use xc_core::store::StorageFormat;

/// Fields to change; `None` leaves a field as it is. `tags` is `--tags`, else `--tag`.
#[derive(Debug)]
pub struct Args {
    pub words: Vec<String>,
    pub description: Option<String>,
    pub priority: Option<String>,
    pub tags: Option<String>,
    /// The flag `tags` came from (`--tags` or `--tag`), named in "set twice" errors.
    pub tags_flag: &'static str,
    pub due: Option<String>,
    pub position: Option<String>,
    pub annotate: Option<String>,
    pub status: Option<String>,
}

pub fn run(cwd: &Path, id: &str, args: Args, today: Date, out: &mut impl Write) -> CmdResult {
    if let Some(ref text) = args.annotate {
        single_line("annotation", text)?;
    }
    let mut edits = Edits::default();
    for (present, field, flag) in [
        (args.description.is_some(), "description", "-d"),
        (args.priority.is_some(), "priority", "--priority"),
        (args.tags.is_some(), "tags", args.tags_flag),
        (args.due.is_some(), "due", "--due"),
    ] {
        if present {
            edits.claim(field, flag)?;
        }
    }
    edits.parse_words(&args.words, Target::Update, today)?;

    if let Some(ref desc) = args.description {
        single_line("description", desc)?;
    }
    if let Some(ref desc) = edits.description {
        single_line("description", desc)?;
    }
    validate_task_fields(args.position.as_deref(), args.due.as_deref(), args.tags.as_deref())?;

    let mut store = Store::load(cwd)?;
    if args.annotate.is_some() {
        annotation::check(&store, id)?;
    } else if !store.doc().tasks.iter().any(|t| t.id == id) {
        return Err(not_found(id).into());
    }
    // An unknown task is reported before a bad flag value, as before words existed.
    let parsed_status = args.status.as_deref().map(parse_status).transpose()?;
    let parsed_priority = args.priority.as_deref().map(parse_priority_arg).transpose()?;

    if !edits.add_depends.is_empty() {
        let existing_ids: HashSet<&str> = store.doc().tasks.iter().map(|t| t.id.as_str()).collect();
        for dep_id in &edits.add_depends {
            if dep_id == id {
                return Err(format!("task #{id} cannot depend on itself").into());
            }
            if !existing_ids.contains(dep_id.as_str()) {
                return Err(not_found(dep_id).into());
            }
        }
    }

    if store.format() == StorageFormat::MdOnly
        && let Some(field) = edits.writes_extra()
    {
        return Err(format!("TODO.md cannot hold {field} (task #{id}): stay on yaml or both").into());
    }

    let task = store.find_task_mut(id).ok_or_else(|| not_found(id))?;
    edits.apply(task);
    if let Some(desc) = args.description {
        task.description = desc;
    }
    if let Some(prio) = parsed_priority {
        task.priority = prio;
    }
    if let Some(t) = args.tags {
        task.tags = parse_tags(&t);
    }
    if args.due.is_some() {
        task.due = args.due;
    }
    if args.position.is_some() {
        task.position = args.position;
    }
    if let Some(new_status) = parsed_status {
        task.status = new_status;
    }
    if let Some(ref text) = args.annotate {
        annotation::append(task, text, today)?;
    }

    store.save()?;
    let suffix = if args.annotate.is_some() {
        ", with annotation"
    } else {
        ""
    };
    writeln!(
        out,
        "{} Updated task #{}{suffix}",
        "✓".paint(palette::SUCCESS),
        id.bold()
    )?;
    Ok(())
}
