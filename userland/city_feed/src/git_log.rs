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
//! Reading the history of a repository: the author of each commit, time and subject,
//! the lines each file gained and lost, and the size of each new blob.

use std::collections::HashMap;

use crate::sh::git;

pub struct Commit {
    pub author: String,
    pub at_s: u64,
    pub subject: String,
    /// path, added, removed, new blob
    pub files: Vec<(String, u32, u32, String)>,
}

pub fn commits(repo: &str) -> Result<Vec<Commit>, String> {
    let fmt = "--format=%x1e%an%x1f%at%x1f%s";
    let text = git(
        repo,
        &[
            "log",
            "--reverse",
            "--no-merges",
            "--no-renames",
            "--raw",
            "--numstat",
            "--no-abbrev",
            fmt,
        ],
        None,
    )?;
    let mut out = Vec::new();
    for chunk in text.split('\x1e').filter(|c| !c.trim().is_empty()) {
        let mut lines = chunk.lines();
        let head: Vec<&str> = lines.next().unwrap_or("").split('\x1f').collect();
        let [author, at, subject] = head[..] else {
            return Err(format!("odd commit line {head:?}"));
        };
        let mut blobs = HashMap::new();
        let mut files = Vec::new();
        for line in lines.filter(|l| !l.is_empty()) {
            if let Some(raw) = line.strip_prefix(':') {
                let (meta, path) = raw.split_once('\t').ok_or("odd raw line")?;
                blobs.insert(path.to_string(), meta.split(' ').nth(3).unwrap_or("").to_string());
            } else {
                let mut f = line.splitn(3, '\t');
                let (a, r, p) =
                    (f.next().unwrap_or(""), f.next().unwrap_or(""), f.next().unwrap_or(""));
                files.push((
                    p.to_string(),
                    a.parse().unwrap_or(0),
                    r.parse().unwrap_or(0),
                    String::new(),
                ));
            }
        }
        for f in &mut files {
            f.3 = blobs.remove(&f.0).unwrap_or_default();
        }
        out.push(Commit {
            author: author.into(),
            at_s: at.parse().unwrap_or(0),
            subject: subject.into(),
            files,
        });
    }
    Ok(out)
}

/// The size of each blob, from one `git cat-file --batch-check`.
pub fn sizes(repo: &str, list: &[Commit]) -> Result<HashMap<String, u64>, String> {
    let blobs: Vec<&str> = list.iter().flat_map(|c| c.files.iter().map(|f| f.3.as_str())).collect();
    let text = git(
        repo,
        &["cat-file", "--batch-check=%(objectname) %(objectsize)"],
        Some(&(blobs.join("\n") + "\n")),
    )?;
    Ok(text
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(id, n)| (id.to_string(), n.parse().unwrap_or(0)))
        .collect())
}
