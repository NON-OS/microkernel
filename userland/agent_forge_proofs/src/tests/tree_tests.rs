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

//! The hash of a worktree is the tree hash of the ABI, a tree reads back as written,
//! and a change has one diff hash however it came about.

use agent_forge::tree::{changes, diff_hash, unified, Tree};
use agent_graph::hash::{file, tree};

use crate::scratch::Scratch;

fn t(files: &[(&str, &str)]) -> Tree {
    let mut out = Tree::default();
    files.iter().for_each(|(p, b)| {
        out.files.insert(p.to_string(), b.as_bytes().to_vec());
    });
    out
}

#[test]
fn a_tree_hashes_as_the_abi_says_and_reads_back() {
    let a = t(&[("src/a.py", "A = 1\n"), ("tests/sealed/t.sh", "true\n")]);
    let entries =
        [(&b"src/a.py"[..], file(b"A = 1\n")), (&b"tests/sealed/t.sh"[..], file(b"true\n"))];
    assert_eq!(a.hash(), tree(&entries));
    let s = Scratch::new("tree");
    a.write(&s.path().join("t")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(Tree::read(&s.path().join("t")).ok(), Some(a));
}

#[test]
fn a_change_has_one_diff_hash() {
    let base = t(&[("src/a", "1\n"), ("src/b", "2\n")]);
    let one = t(&[("src/a", "1\n"), ("src/c", "3\n")]);
    let c = changes(&base, &one);
    assert_eq!(c.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(), ["src/b", "src/c"]);
    assert_eq!(diff_hash(&c), diff_hash(&changes(&base, &one.clone())));
    let other = t(&[("src/a", "1\n"), ("src/c", "4\n")]);
    assert_ne!(diff_hash(&c), diff_hash(&changes(&base, &other)));
    assert!(changes(&base, &base).is_empty());
}

#[test]
fn a_reviewer_reads_a_line_diff() {
    let base = t(&[("src/a", "one\ntwo\nthree\n")]);
    let after = t(&[("src/a", "one\n2\nthree\n"), ("src/n", "new\n")]);
    let text = unified(&changes(&base, &after));
    assert_eq!(text, "--- a/src/a\n+++ b/src/a\n@@\n one\n-two\n+2\n three\n--- /dev/null\n+++ b/src/n\n@@\n+new\n");
}
