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
//! How the edits of a coder are read and applied: EDIT blocks of SEARCH/REPLACE
//! hunks, each applied only where its lines occur once in the file as the
//! hunks before it left it, and never read as a whole file.

use agent_forge::agents::{edits, patched, patches, Patch};

const FILE: &str = "def a():\n    return 1\n\ndef b():\n    return 2\n";

fn hunk(search: &str, replace: &str) -> String {
    format!("<<<<<<< SEARCH\n{search}=======\n{replace}>>>>>>> REPLACE\n")
}

#[test]
fn an_edit_block_is_its_hunks_and_no_whole_file() {
    let body = hunk("    return 1\n", "    return 10\n") + &hunk("def b():\n", "def bee():\n");
    let answer = format!(
        "Done.\n**EDIT: `src/m.py`**\n```python\n{body}```\nFILE: src/n.py\n```\nN = 1\n```\n"
    );
    let got = patches(&answer);
    let want = Patch {
        path: "src/m.py".into(),
        hunks: vec![
            ("    return 1\n".into(), "    return 10\n".into()),
            ("def b():\n".into(), "def bee():\n".into()),
        ],
    };
    assert_eq!(got, [want]);
    assert_eq!(edits(&answer).len(), 1, "the FILE block alone is a whole file");
    assert_eq!(edits(&answer)[0].path, "src/n.py");
}

#[test]
fn an_edit_path_is_held_to_the_worktree() {
    for bad in ["../x.py", "/etc/passwd", "src/../../x"] {
        let a = format!("EDIT: {bad}\n```\n{}```\n", hunk("x\n", "y\n"));
        assert!(patches(&a).is_empty(), "{bad}");
    }
    let two = format!(
        "EDIT: src/m.py\n```\n{}```\nedit: src/m.py\n```\n{}```\n",
        hunk("a\n", "b\n"),
        hunk("c\n", "d\n")
    );
    assert_eq!(patches(&two)[0].hunks.len(), 2, "a path's blocks join in order");
}

#[test]
fn a_hunk_applies_only_where_its_lines_occur_once() {
    let h = |s: &str, r: &str| (s.to_string(), r.to_string());
    let both = [h("    return 1\n", "    return 10\n"), h("def b():\n", "def bee():\n")];
    assert_eq!(
        patched(FILE, &both).unwrap(),
        "def a():\n    return 10\n\ndef bee():\n    return 2\n"
    );
    assert_eq!(patched(FILE, &[h("    return 3\n", "x\n")]), Err(0), "not in the file");
    assert!(patched(FILE, &[h("    return", "x")]).is_err(), "twice");
    assert_eq!(patched(FILE, &[h("", "x\n")]), Err(0), "an empty search is no place");
    // Hunks apply in order, each to what the one before left.
    let chain = [h("    return 1\n", "    return 3\n"), h("    return 3\n", "    return 4\n")];
    assert!(patched(FILE, &chain).unwrap().contains("return 4"));
    assert_eq!(patched(FILE, &[both[0].clone(), h("    return 9\n", "")]), Err(1));
    // A file without a last newline keeps its ending.
    assert_eq!(patched("x = 1", &[h("x = 1\n", "x = 2\n")]).unwrap(), "x = 2");
}

#[test]
fn an_edit_of_one_line_costs_its_lines_not_the_file() {
    let file: String = (0..200).map(|k| format!("def f{k}(x):\n    return x + {k}\n\n")).collect();
    let edit = format!(
        "EDIT: src/f.py\n```\n{}```\n",
        hunk("def f150(x):\n    return x + 150\n", "def f150(x):\n    return x - 150\n")
    );
    let whole = format!("FILE: src/f.py\n```\n{}```\n", file.replace("x + 150", "x - 150"));
    let p = &patches(&edit)[0];
    assert_eq!(patched(&file, &p.hunks).unwrap(), file.replace("x + 150", "x - 150"));
    assert!(edit.len() * 40 < whole.len(), "{} against {}", edit.len(), whole.len());
}

#[test]
fn a_hunk_left_open_ends_at_the_fence_or_the_next_hunk() {
    let open = |search: &str, replace: &str| format!("<<<<<<< SEARCH\n{search}=======\n{replace}");
    let last = open("    return 2\n", "    return 20\n\n");
    let answer = format!("EDIT: src/m.py\n```\n{last}```\n");
    let want = ("    return 2\n".to_string(), "    return 20\n".to_string());
    assert_eq!(patches(&answer)[0].hunks, [want], "the fence closes it");
    let two = open("    return 1\n", "    return 10\n") + &hunk("def b():\n", "def bee():\n");
    let got = &patches(&format!("EDIT: src/m.py\n```\n{two}{last}```\n"))[0].hunks;
    let first = ("    return 1\n".to_string(), "    return 10\n".to_string());
    assert_eq!(got[0], first, "the next hunk closes it");
    assert_eq!(got.len(), 3);
    let fixed = patched(FILE, got).unwrap();
    assert_eq!(fixed, "def a():\n    return 10\n\ndef bee():\n    return 20\n");
}

#[test]
fn a_hunk_with_no_split_line_splits_at_its_replace_line_when_lines_follow() {
    let body = "<<<<<<< SEARCH\n    return 2\n>>>>>>> REPLACE\n    return 20\n";
    let got = &patches(&format!("EDIT: src/m.py\n```\n{body}```\n"))[0].hunks;
    assert_eq!(got, &[("    return 2\n".to_string(), "    return 20\n".to_string())]);
    let bare = "<<<<<<< SEARCH\n    return 2\n>>>>>>> REPLACE\n\n";
    assert!(patches(&format!("EDIT: src/m.py\n```\n{bare}```\n")).is_empty(), "no delete");
    let lost = "<<<<<<< SEARCH\n    return 1\n";
    let both = format!("EDIT: src/m.py\n```\n{lost}{}```\n", hunk("def b():\n", "def c():\n"));
    let only = ("def b():\n".to_string(), "def c():\n".to_string());
    assert_eq!(patches(&both)[0].hunks, [only], "a hunk with neither line is passed by");
}
