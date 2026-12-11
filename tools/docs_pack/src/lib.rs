// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Build the Docs app pack from a repository checkout: read the manifest,
//! sort every page under `docs/` into its section, and hand the shipped
//! pages, the pages left out and a repository path test to
//! `nonos_docs_core::pack::build`.

pub mod json;
pub mod manifest;
pub mod nav;

use std::fs;
use std::path::{Path, PathBuf};

pub use nonos_docs_core::pack::Problem;
use nonos_docs_core::pack::{build, PageIn};

/// What a pack holds.
#[derive(Debug)]
pub struct Built {
    pub bytes: Vec<u8>,
    pub problems: Vec<Problem>,
    pub sections: usize,
    pub pages: usize,
    pub left_out: usize,
    /// The tasks of `docs/nav.json`, every page placed.
    pub tasks: Vec<nav::Resolved>,
}

/// Build the pack for the checkout at `repo`.
pub fn pack_repo(repo: &Path) -> Result<Built, String> {
    let docs = repo.join("docs");
    let man = fs::read_to_string(docs.join("ship-manifest.toml"))
        .map_err(|e| format!("ship-manifest.toml: {e}"))?;
    let sections = manifest::read(&man)?;
    let mut all = Vec::new();
    walk(&docs, &docs, &mut all)?;
    all.sort();
    let tasks = nav::check(&docs, &all, &sections)?;
    let mut shipped: Vec<(usize, String, String)> = Vec::new();
    let mut others: Vec<(String, String)> = Vec::new();
    for rel in all {
        let src = fs::read_to_string(docs.join(&rel)).map_err(|e| format!("{rel}: {e}"))?;
        let s = section_of(&sections, &rel)
            .ok_or_else(|| format!("docs/{rel}: no section in ship-manifest.toml"))?;
        if ships(&sections, &rel) {
            shipped.push((s, rel, src));
        } else {
            others.push((rel, src));
        }
    }
    let order: Vec<usize> = (0..sections.len()).filter(|&i| sections[i].ship).collect();
    shipped.sort_by_key(|(s, rel, _)| {
        (order.iter().position(|o| o == s), !rel.ends_with("README.md"), rel.clone())
    });
    let titles: Vec<&str> = order.iter().map(|&i| sections[i].title.as_str()).collect();
    let pages: Vec<PageIn> = shipped
        .iter()
        .map(|(s, rel, src)| PageIn {
            path: rel,
            section: order.iter().position(|o| o == s).unwrap_or(0) as u32,
            src,
        })
        .collect();
    let rest: Vec<(&str, &str)> = others.iter().map(|(p, s)| (p.as_str(), s.as_str())).collect();
    let in_repo = |p: &str| !p.contains("..") && repo.join(p).exists();
    let (bytes, problems) = build(&titles, &pages, &rest, &in_repo);
    Ok(Built {
        bytes,
        problems,
        sections: titles.len(),
        pages: pages.len(),
        left_out: others.len(),
        tasks,
    })
}

/// Whether the manifest ships a `docs/`-relative page.
pub fn ships(sections: &[manifest::Section], rel: &str) -> bool {
    section_of(sections, rel).is_some_and(|s| {
        let sec = &sections[s];
        sec.ship && !sec.skip.iter().any(|k| rel.starts_with(&format!("{}/{k}/", sec.dir)))
    })
}

/// The manifest section of a `docs/`-relative page: the section whose
/// directory holds it, and `.` for a page directly under `docs/`.
fn section_of(sections: &[manifest::Section], rel: &str) -> Option<usize> {
    let dir = rel.split_once('/').map_or(".", |(d, _)| d);
    sections.iter().position(|s| s.dir == dir)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(root, &p, out)?;
        } else if p.extension().is_some_and(|x| x == "md") {
            let rel = p.strip_prefix(root).map_err(|e| e.to_string())?;
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}
