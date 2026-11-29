//! Drift guard: the YAML xc writes must always validate against `docs/schema/todo.schema.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;
use xc_core::model::{Actor, Comment, Priority, Status, Task};
use xc_core::store::{StorageFormat, Store};

fn schema() -> serde_json::Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/schema/todo.schema.json");
    let raw = fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

fn validation_errors(value: &serde_json::Value) -> Vec<String> {
    let validator = jsonschema::validator_for(&schema()).unwrap_or_else(|error| panic!("compile schema: {error}"));
    validator
        .iter_errors(value)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect()
}

fn errors(yaml: &str) -> Vec<String> {
    let value: serde_json::Value =
        serde_yaml_ng::from_str(yaml).unwrap_or_else(|error| panic!("parse yaml: {error}\n{yaml}"));
    validation_errors(&value)
}

fn assert_valid(yaml: &str) {
    let found = errors(yaml);
    assert!(found.is_empty(), "expected no errors, got {found:?}\n{yaml}");
}

#[test]
fn fresh_init_validates() {
    let dir = tempdir().unwrap();
    Store::init(dir.path(), StorageFormat::YamlOnly, Some("demo".to_string()))
        .unwrap()
        .save()
        .unwrap();

    assert_valid(&fs::read_to_string(dir.path().join("TODO.yaml")).unwrap());
}

#[test]
fn every_field_validates() {
    let dir = tempdir().unwrap();
    let mut store = Store::init(dir.path(), StorageFormat::YamlOnly, Some("demo".to_string())).unwrap();

    let mut task = Task::new("Cd34", "Every field");
    task.status = Status::Blocked;
    task.blocked_reason = Some("Waiting on the API".to_string());
    task.priority = Some(Priority::High);
    task.due = Some("2026-12-01 10:00".to_string());
    task.tags = vec!["bug".to_string(), "ux".to_string()];
    task.actors = vec!["Alex".to_string()];
    task.comments = vec!["c001".to_string()];
    task.created = Some("2026-11-28".to_string());
    task.position = Some("crates/xc/src/main.rs:12".to_string());
    task.meta.insert("urgency".to_string(), serde_json::json!(16.5));
    task.meta.insert("effort".to_string(), serde_json::json!("S"));
    task.extra.insert(
        "project".to_string(),
        serde_yaml_ng::Value::String("web.auth".to_string()),
    );
    task.extra.insert(
        "depends".to_string(),
        serde_yaml_ng::Value::Sequence(vec![serde_yaml_ng::Value::String("Ab12".to_string())]),
    );
    task.extra.insert(
        "wait".to_string(),
        serde_yaml_ng::Value::String("2026-12-05".to_string()),
    );
    let mut annotation = serde_yaml_ng::Mapping::new();
    annotation.insert(
        serde_yaml_ng::Value::String("entry".to_string()),
        serde_yaml_ng::Value::String("2026-11-28".to_string()),
    );
    annotation.insert(
        serde_yaml_ng::Value::String("description".to_string()),
        serde_yaml_ng::Value::String("note".to_string()),
    );
    task.extra.insert(
        "annotations".to_string(),
        serde_yaml_ng::Value::Sequence(vec![serde_yaml_ng::Value::Mapping(annotation)]),
    );
    task.extra
        .insert("effort_points".to_string(), serde_yaml_ng::Value::from(3));
    store.add_task(task);
    store.add_task(Task::new("Ab12", "No optional fields"));

    store.doc_mut().actors.push(Actor {
        id: "Al01".to_string(),
        pseudo: "Alex".to_string(),
        pic: Some("https://example.com/alex.png".to_string()),
        actor_type: Some("person".to_string()),
        extra: BTreeMap::new(),
    });
    store.doc_mut().comments.push(Comment {
        id: "c001".to_string(),
        text: "From review".to_string(),
        task_id: "Cd34".to_string(),
        actors: vec!["Al01".to_string()],
        extra: BTreeMap::new(),
    });
    store
        .doc_mut()
        .extra
        .insert("owner".to_string(), serde_yaml_ng::Value::String("web".to_string()));
    store.save().unwrap();

    assert_valid(&fs::read_to_string(dir.path().join("TODO.yaml")).unwrap());
}

#[test]
fn lists_and_nulls_validate() {
    assert_valid(
        r"
project: demo
tasks:
  - id: Ab12
    status: Todo
    description: Task with nulls and empty lists
    due: null
    priority: null
    tags: []
    depends: []
",
    );
}

#[test]
fn annotation_extra_keys_validate() {
    assert_valid(
        r"
tasks:
  - id: Ab12
    status: Todo
    description: Task with an annotated note
    annotations:
      - entry: 2026-11-25
        description: old
        foo: bar
",
    );
}

#[test]
#[ignore = "one-off: set XC_SCHEMA_FILE"]
fn external_file_validates() {
    let path = std::env::var("XC_SCHEMA_FILE").expect("set XC_SCHEMA_FILE");
    let yaml = fs::read_to_string(&path).expect("read the file named by XC_SCHEMA_FILE");
    let found = errors(&yaml);
    assert!(
        found.is_empty(),
        "the file has {} error(s):\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn rejects_invalid() {
    let invalid = [
        (
            "lowercase status",
            "tasks:\n  - id: Ab12\n    status: todo\n    description: Lowercase status\n",
        ),
        (
            "unknown status",
            "tasks:\n  - id: Ab12\n    status: Waiting\n    description: Unknown status\n",
        ),
        (
            "short id",
            "tasks:\n  - id: ab\n    status: Todo\n    description: Short id\n",
        ),
        (
            "unknown priority",
            "tasks:\n  - id: Ab12\n    status: Todo\n    description: Unknown priority\n    priority: Urgent\n",
        ),
        (
            "short date",
            "tasks:\n  - id: Ab12\n    status: Todo\n    description: Short date\n    due: 2026-12-1\n",
        ),
        (
            "bad dependency id",
            "tasks:\n  - id: Ab12\n    status: Todo\n    description: Bad dependency\n    depends: [x]\n",
        ),
        (
            "non-numeric urgency",
            "tasks:\n  - id: Ab12\n    status: Todo\n    description: Bad urgency\n    meta: {urgency: high}\n",
        ),
        (
            "annotation without description",
            "tasks:\n  - id: Ab12\n    status: Todo\n    description: Annotated\n    annotations:\n      - entry: 2026-11-25\n",
        ),
        ("task without description", "tasks:\n  - id: Ab12\n    status: Todo\n"),
    ];

    for (case, yaml) in invalid {
        let found = errors(yaml);
        assert!(!found.is_empty(), "case '{case}' was accepted:\n{yaml}");
    }
}
