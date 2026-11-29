//! `xc add`: create a task, or attach a comment to one with `--task-id`.

use super::annotation;
use super::prelude::*;
use super::{not_found, parse_priority_arg, parse_tags};
use std::collections::{BTreeMap, HashSet};
use xc_core::date::Date;
use xc_core::edit::{Edits, Target};
use xc_core::id::generate_id;
use xc_core::model::{Comment, Task};
use xc_core::store::StorageFormat;

/// `add`'s options; `words` holds description and field words, `task` is the literal `--task` flag.
#[derive(Debug)]
pub struct Args {
    pub words: Vec<String>,
    pub task: Option<String>,
    pub task_id: Option<String>,
    pub priority: Option<String>,
    pub tags: Option<String>,
    pub due: Option<String>,
    pub position: Option<String>,
    pub comment: Option<String>,
    pub annotate: Option<String>,
}

pub fn run(cwd: &Path, args: Args, today: Date, out: &mut impl Write) -> CmdResult {
    if let Some(ref text) = args.annotate {
        single_line("annotation", text)?;
    }
    if args.task_id.is_some() && args.annotate.is_some() {
        return Err("--annotate cannot be used with --task-id".into());
    }
    if let Some(target_id) = args.task_id {
        let text = args
            .comment
            .or(args.task)
            .or_else(|| (!args.words.is_empty()).then(|| args.words.join(" ")))
            .ok_or("comment text is required when specifying --task-id")?;
        single_line("comment", &text)?;
        let mut store = Store::load(cwd)?;
        return add_comment(&mut store, &target_id, text, out);
    }

    let mut edits = Edits::default();
    if args.task.is_some() {
        edits.claim("description", "--task")?;
    }
    if args.priority.is_some() {
        edits.claim("priority", "--priority")?;
    }
    if args.tags.is_some() {
        edits.claim("tags", "--tags")?;
    }
    if args.due.is_some() {
        edits.claim("due", "--due")?;
    }
    edits.parse_words(&args.words, Target::Add, today)?;

    let desc = args
        .task
        .or_else(|| edits.description.clone())
        .ok_or("task description is required (e.g. `xc add \"Task description\"`)")?;
    single_line("description", &desc)?;
    if let Some(ref c) = args.comment {
        single_line("comment", c)?;
    }
    validate_task_fields(args.position.as_deref(), args.due.as_deref(), args.tags.as_deref())?;

    let mut store = Store::load(cwd)?;
    let existing_ids: HashSet<String> = store.doc().tasks.iter().map(|t| t.id.clone()).collect();
    for dep_id in &edits.add_depends {
        if !existing_ids.contains(dep_id) {
            return Err(not_found(dep_id).into());
        }
    }
    let new_id = generate_id(&existing_ids);

    // The refusals name the new ID, so they run after generation and before any write.
    if store.format() == StorageFormat::MdOnly {
        if args.annotate.is_some() {
            return Err(annotation::md_refusal(&new_id).into());
        }
        if let Some(field) = edits.writes_extra() {
            return Err(format!("TODO.md cannot hold {field} (task #{new_id}): stay on yaml or both").into());
        }
    }

    let mut new_task = Task::new(&new_id, &desc);
    edits.apply(&mut new_task);
    if let Some(p) = args.priority {
        new_task.priority = parse_priority_arg(&p)?;
    }
    if let Some(t) = args.tags {
        new_task.tags = parse_tags(&t);
    }
    if args.due.is_some() {
        new_task.due = args.due;
    }
    new_task.position = args.position;
    if let Some(c) = args.comment {
        new_task.comments.push(attach_comment(&mut store, &new_id, c));
    }
    if let Some(ref text) = args.annotate {
        annotation::append(&mut new_task, text, today)?;
    }

    store.add_task(new_task);
    store.save()?;
    let suffix = if args.annotate.is_some() {
        ", with annotation"
    } else {
        ""
    };
    writeln!(
        out,
        "{} Added task #{new_id} \"{desc}\"{suffix}",
        "✓".paint(palette::SUCCESS)
    )?;
    Ok(())
}

fn add_comment(store: &mut Store, target_id: &str, text: String, out: &mut impl Write) -> CmdResult {
    if store.find_task_mut(target_id).is_none() {
        return Err(not_found(target_id).into());
    }
    let comment_id = attach_comment(store, target_id, text);
    if let Some(task) = store.find_task_mut(target_id) {
        task.comments.push(comment_id);
    }
    store.save()?;
    writeln!(
        out,
        "{} Added comment to task #{target_id}",
        "✓".paint(palette::SUCCESS)
    )?;
    Ok(())
}

/// Adds a comment for `task_id` to the document and returns its new ID.
fn attach_comment(store: &mut Store, task_id: &str, text: String) -> String {
    let existing: HashSet<String> = store.doc().comments.iter().map(|c| c.id.clone()).collect();
    let comment_id = generate_id(&existing);
    store.doc_mut().comments.push(Comment {
        id: comment_id.clone(),
        text,
        task_id: task_id.to_string(),
        actors: Vec::new(),
        extra: BTreeMap::new(),
    });
    comment_id
}
