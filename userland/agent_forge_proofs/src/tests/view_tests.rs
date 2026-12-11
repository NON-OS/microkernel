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
//! A coder working in a repository is shown what fits its context: the file
//! the prompt names first, then its own folders, within a budget, and every
//! file left out by name; a small project is shown whole.

use agent_forge::agents::{coder, CoderBrief};
use agent_forge::tree::Tree;

fn tree(files: &[(&str, usize)]) -> Tree {
    let mut t = Tree::default();
    for (p, n) in files {
        t.files.insert(p.to_string(), vec![b'x'; *n]);
    }
    t
}

fn shown(t: &Tree, prompt: &str, writes: &[&str]) -> String {
    let writes: Vec<String> = writes.iter().map(|w| w.to_string()).collect();
    let b = CoderBrief {
        prompt,
        task: "fix it",
        writes: &writes,
        proves: &[],
        tree: t,
        failure: None,
        pay: None,
    };
    coder(&b).iter().map(|m| m.text.clone()).collect()
}

#[test]
fn a_repository_is_cut_to_what_the_prompt_names_and_the_tasks_folders() {
    let mut files: Vec<(String, usize)> =
        (0..200).map(|i| (format!("lib/src/f{i:03}.rs"), 900)).collect();
    files.push(("lib/src/time/clock_page_read.rs".into(), 2000));
    let refs: Vec<(&str, usize)> = files.iter().map(|(p, n)| (p.as_str(), *n)).collect();
    let text =
        shown(&tree(&refs), "the code in src/time/clock_page_read.rs warns", &["lib/src/time"]);
    let whole = text.matches("\nFILE: lib/").count();
    assert!(text.contains("FILE: lib/src/time/clock_page_read.rs\n"), "the named file is shown");
    assert_eq!(whole, 1 + (12_000 - 2000) / 900, "{whole} files shown");
    assert!(text.contains("and 129 more files"), "{}", &text[text.len().saturating_sub(300)..]);
    assert!(text.len() < 16_000, "{} bytes", text.len());
}

#[test]
fn a_small_project_is_shown_whole() {
    let text = shown(&tree(&[("src/a.py", 100), ("src/b.py", 200)]), "two modules", &["src"]);
    assert_eq!(text.matches("\nFILE: src/").count(), 2);
    assert!(!text.contains("not shown"));
}
