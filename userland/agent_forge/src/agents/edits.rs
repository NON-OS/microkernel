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

//! The files a model wrote: each `FILE: <path>` line followed by a fenced
//! block whose body is the file, whole, or a fenced block whose first line
//! is that line in a comment (`# FILE: <path>`, `// FILE: <path>`). Anything else in the answer is talk
//! and is ignored. A path is read as the model meant it, relative to the
//! worktree; one that leaves the worktree is no edit at all.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub path: String,
    pub content: Vec<u8>,
}

pub fn edits(answer: &str) -> Vec<Edit> {
    let lines: Vec<&str> = answer.lines().collect();
    let mut out: Vec<Edit> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let fence = |k: &usize| lines[*k].trim_start().starts_with("```");
        // An EDIT block is passed whole: its closing fence opens no file.
        if named_after(lines[i], "EDIT:").is_some() {
            let shut = |o: usize| (o + 1..lines.len()).find(|k| lines[*k].trim() == "```");
            let open = (i + 1..lines.len().min(i + 3)).find(fence);
            i = open.map_or(i, |o| shut(o).unwrap_or(lines.len())) + 1;
            continue;
        }
        // A fence whose first line names the file in a comment is that file,
        // the line of the name left out.
        let inside = (fence(&i) && i + 1 < lines.len()).then(|| named(uncommented(lines[i + 1])));
        let (path, open, body) = match (named(lines[i]), inside.flatten()) {
            (Some(path), _) => match (i + 1..lines.len().min(i + 3)).find(fence) {
                Some(open) => (path, open, open + 1),
                None => {
                    i += 1;
                    continue;
                }
            },
            (None, Some(path)) => (path, i, i + 2),
            (None, None) => {
                i += 1;
                continue;
            }
        };
        let close =
            (open + 1..lines.len()).find(|k| lines[*k].trim() == "```").unwrap_or(lines.len());
        let mut content = lines[body.min(close)..close].join("\n");
        content.push('\n');
        out.retain(|e| e.path != path);
        out.push(Edit { path, content: content.into_bytes() });
        i = close + 1;
    }
    out
}

/// `line` without the `//` a comment opens with; `#` is cleaned by `named`.
fn uncommented(line: &str) -> &str {
    let t = line.trim_start();
    t.strip_prefix("//").unwrap_or(t)
}

/// The path a `FILE:` line names, cleaned of the marks models put round it.
fn named(line: &str) -> Option<String> {
    named_after(line, "FILE:")
}

/// The path a line opening with `mark` (`FILE:`, `EDIT:`, in any case)
/// names, cleaned of the marks models put round it.
pub(super) fn named_after(line: &str, mark: &str) -> Option<String> {
    let t = line.trim().trim_start_matches(['#', '*', ' ']);
    let head = t.get(..mark.len())?;
    let rest = head.eq_ignore_ascii_case(mark).then(|| &t[mark.len()..])?;
    let p = rest.trim().trim_matches(['`', '*', '"', '\'', ' ']);
    let p = p.strip_prefix("/tmp/wt/").or_else(|| p.strip_prefix("./")).unwrap_or(p);
    clean(p)
}

fn clean(p: &str) -> Option<String> {
    let ok = !p.is_empty()
        && p.len() <= 200
        && p.bytes().all(|b| b.is_ascii_graphic() && b != b',')
        && p.split('/').all(|part| !part.is_empty() && part != "." && part != "..");
    ok.then(|| p.to_string())
}
