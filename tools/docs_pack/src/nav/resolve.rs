// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Place every page of `docs/` in one task or in `reference_only`, and
//! refuse a file that leaves a page out, places one twice, names a path
//! that does not exist, or states `ship` against the manifest.

use super::Nav;

/// A task with its pages in reading order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    pub id: String,
    pub title: String,
    pub ship: bool,
    pub pages: Vec<String>,
}

/// The title of a page: its first line that is not blank, when it is an H1.
pub fn title_of(src: &str) -> Option<&str> {
    let first = src.lines().find(|l| !l.trim().is_empty())?;
    first.strip_prefix("# ").map(str::trim).filter(|t| !t.is_empty())
}

/// `pages` are every page under `docs/`, relative to it and sorted;
/// `shipped` says whether the manifest ships one.
pub fn resolve(
    nav: &Nav,
    pages: &[String],
    shipped: &dyn Fn(&str) -> bool,
) -> Result<Vec<Resolved>, String> {
    // Owner of each entry: a task index, or the length of tasks for reference_only.
    let refs = nav.tasks.len();
    let mut entries: Vec<(usize, &str)> = Vec::new();
    for (i, t) in nav.tasks.iter().enumerate() {
        entries.extend(t.pages.iter().map(|p| (i, p.as_str())));
    }
    entries.extend(nav.reference_only.iter().map(|p| (refs, p.as_str())));
    let mut seen: Vec<&str> = Vec::new();
    for (_, e) in &entries {
        if seen.contains(e) {
            return Err(format!("nav.json: `{e}` is given twice"));
        }
        seen.push(e);
        let exists = match e.strip_suffix('/') {
            Some(_) => pages.iter().any(|p| p.starts_with(e)),
            None => pages.iter().any(|p| p == e),
        };
        if !exists {
            return Err(format!("nav.json: `{e}` names no page under docs/"));
        }
    }
    let mut out: Vec<Resolved> = nav
        .tasks
        .iter()
        .map(|t| Resolved { id: t.id.clone(), title: t.title.clone(), ship: t.ship, pages: vec![] })
        .collect();
    for (o, e) in &entries {
        if *o == refs {
            continue;
        }
        if !e.ends_with('/') {
            out[*o].pages.push(e.to_string());
            continue;
        }
        let mut claimed: Vec<&String> = pages
            .iter()
            .filter(|p| !entries.iter().any(|(_, x)| x == p))
            .filter(|p| longest_dir(&entries, p) == Some(*e))
            .collect();
        claimed.sort_by_key(|p| (dir_of(p).to_string(), !p.ends_with("README.md"), p.to_string()));
        out[*o].pages.extend(claimed.into_iter().cloned());
    }
    let placed = |p: &String| seen.contains(&p.as_str()) || longest_dir(&entries, p).is_some();
    if let Some(p) = pages.iter().find(|p| !placed(p)) {
        return Err(format!("nav.json: docs/{p} is in no task and not reference_only"));
    }
    for t in &out {
        if t.ship != t.pages.iter().any(|p| shipped(p)) {
            return Err(format!(
                "nav.json: task `{}` says ship {} against the manifest",
                t.id, t.ship
            ));
        }
    }
    for g in &nav.generated {
        if !out.iter().any(|t| t.pages.contains(g)) {
            return Err(format!("nav.json: generated `{g}` is in no task"));
        }
    }
    Ok(out)
}

fn longest_dir<'a>(entries: &[(usize, &'a str)], page: &str) -> Option<&'a str> {
    let dirs = entries.iter().filter(|(_, e)| e.ends_with('/') && page.starts_with(e));
    dirs.map(|(_, e)| *e).max_by_key(|e| e.len())
}

fn dir_of(p: &str) -> &str {
    p.rsplit_once('/').map_or("", |(d, _)| d)
}
