#!/usr/bin/env rust-script
//! Claude Code SessionEnd hook: remove this session's entry from the
//! role registries the statusLine reads (`statusline-role.rs`), so ended
//! sessions never leave stale role labels behind. Both registries are
//! consulted — the global `~/.claude/session-roles.json` and the
//! project's `.agent-plans/session-roles.json` — mirroring the reader.
//! Every failure mode (missing file, unparsable JSON, absent entry) is a
//! silent no-op: a cleanup hook must never break a session's shutdown.
//!
//! ```cargo
//! [dependencies]
//! serde_json = "1"
//! ```
#![forbid(unsafe_code)]
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Remove `session_id` from the JSON object map at `map_path`, rewriting
/// the file only when the entry existed. Silent on any failure.
fn remove_entry(map_path: &Path, session_id: &str) {
    let Ok(contents) = std::fs::read_to_string(map_path) else {
        return;
    };
    let Ok(mut map) = serde_json::from_str::<Value>(&contents) else {
        return;
    };
    let Some(object) = map.as_object_mut() else {
        return;
    };
    if object.remove(session_id).is_some() {
        if let Ok(rendered) = serde_json::to_string_pretty(&map) {
            let _ = std::fs::write(map_path, rendered + "\n");
        }
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        return;
    }
    let payload: Value = serde_json::from_str(&input).unwrap_or(Value::Null);
    let Some(session_id) = payload.get("session_id").and_then(Value::as_str) else {
        return;
    };
    if session_id.is_empty() {
        return;
    }

    let mut registries: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        registries.push(Path::new(&home).join(".claude/session-roles.json"));
    }
    if let Some(dir) = payload.pointer("/workspace/current_dir").and_then(Value::as_str) {
        registries.push(Path::new(dir).join(".agent-plans/session-roles.json"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        registries.push(cwd.join(".agent-plans/session-roles.json"));
    }
    for registry in registries {
        remove_entry(&registry, session_id);
    }
}
