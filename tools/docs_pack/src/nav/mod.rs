// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `docs/nav.json`: the task navigation the website and the Docs app share.
//!
//! ```json
//! { "tasks": [ { "id": "install", "title": "Install", "ship": true,
//!                "pages": ["install/README.md", "install/"] } ],
//!   "generated": [], "reference_only": ["roadmap/"] }
//! ```
//!
//! The eight tasks come in the order of `TASKS`. A page entry is a path
//! under `docs/`; an entry ending in `/` takes every page under that
//! directory that no page entry and no longer directory entry takes. Every
//! page lands in exactly one task or in `reference_only`. `ship` says
//! whether the Docs app shows the task: it is true exactly when the
//! manifest ships one of its pages. A `generated` page is written by a
//! tool, and must sit in a task. Titles are not stored: each page in a
//! task gives its own as its first line, an H1 (`resolve`).

mod repo;
mod resolve;

pub use repo::check;
pub use resolve::{resolve, title_of, Resolved};

use crate::json::{parse, Value};

/// The tasks, in order.
pub const TASKS: [&str; 8] =
    ["install", "use", "nsh", "proven", "build", "verify", "develop", "audit"];

/// One task as the file gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub ship: bool,
    pub pages: Vec<String>,
}

/// The whole file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Nav {
    pub tasks: Vec<Task>,
    pub generated: Vec<String>,
    pub reference_only: Vec<String>,
}

/// Read `docs/nav.json`: exactly the keys above, the tasks of `TASKS` in
/// that order.
pub fn read(src: &str) -> Result<Nav, String> {
    let top = map(parse(src)?, "the file", &["tasks", "generated", "reference_only"])?;
    let mut nav = Nav {
        tasks: Vec::new(),
        generated: strings(&top[1], "generated")?,
        reference_only: strings(&top[2], "reference_only")?,
    };
    let Value::List(tasks) = &top[0] else {
        return Err("nav.json: tasks is not an array".into());
    };
    for t in tasks {
        let f = map(t.clone(), "a task", &["id", "title", "ship", "pages"])?;
        let (Value::Str(id), Value::Str(title), Value::Bool(ship)) = (&f[0], &f[1], &f[2]) else {
            return Err("nav.json: a task needs a string id and title and a boolean ship".into());
        };
        let pages = strings(&f[3], id)?;
        nav.tasks.push(Task { id: id.clone(), title: title.clone(), ship: *ship, pages });
    }
    let ids: Vec<&str> = nav.tasks.iter().map(|t| t.id.as_str()).collect();
    if ids != TASKS {
        return Err(format!("nav.json: tasks are {ids:?}, not {TASKS:?}"));
    }
    Ok(nav)
}

/// The values of an object with exactly `keys`, in that order.
fn map(v: Value, what: &str, keys: &[&str]) -> Result<Vec<Value>, String> {
    let Value::Map(kv) = v else {
        return Err(format!("nav.json: {what} is not an object"));
    };
    let got: Vec<&str> = kv.iter().map(|(k, _)| k.as_str()).collect();
    if got.len() != keys.len() || keys.iter().any(|k| !got.contains(k)) {
        return Err(format!("nav.json: {what} has keys {got:?}, not {keys:?}"));
    }
    let find = |k: &&str| kv.iter().find(|(g, _)| g == k).map(|(_, v)| v.clone());
    Ok(keys.iter().filter_map(find).collect())
}

fn strings(v: &Value, what: &str) -> Result<Vec<String>, String> {
    let Value::List(items) = v else {
        return Err(format!("nav.json: {what} is not an array"));
    };
    items
        .iter()
        .map(|i| match i {
            Value::Str(s) if !s.is_empty() && !s.starts_with('/') && !s.contains("..") => {
                Ok(s.clone())
            }
            _ => Err(format!("nav.json: {what} holds an entry that is not a docs/ path")),
        })
        .collect()
}
