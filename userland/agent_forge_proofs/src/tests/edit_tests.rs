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

//! How an answer is read: the files a coder wrote, and the verdict of a reviewer.

use agent_forge::agents::{approves, edits, Edit};

/// An EDIT block, then a file whole: the EDIT block is read by
/// agents::patch, and its closing fence, with the FILE line after it, is
/// no fence that opens a file named on its first line.
#[test]
fn a_file_after_an_edit_block_is_read_whole() {
    let answer = "EDIT: src/sum.sh\n```\n<<<<<<< SEARCH\na\n=======\nb\n>>>>>>> REPLACE\n```\n\
                  FILE: src/add.sh\n```\n. src/sum.sh\n```\n";
    let file = Edit { path: "src/add.sh".into(), content: b". src/sum.sh\n".to_vec() };
    assert_eq!(edits(answer), [file]);
    assert_eq!(paths("EDIT: src/x.py\n```\nx\n"), Vec::<String>::new(), "an EDIT left open");
}

fn paths(answer: &str) -> Vec<String> {
    edits(answer).into_iter().map(|e| e.path).collect()
}

#[test]
fn each_file_block_is_one_whole_file() {
    let answer = "Here it is.\nFILE: src/a.py\n```python\ndef a():\n    return 1\n```\nand\n**FILE: `src/b.py`**\n```\nB = 2\n```\n";
    let got = edits(answer);
    assert_eq!(
        got,
        [
            Edit { path: "src/a.py".into(), content: b"def a():\n    return 1\n".to_vec() },
            Edit { path: "src/b.py".into(), content: b"B = 2\n".to_vec() },
        ]
    );
}

#[test]
fn a_path_is_read_as_the_model_meant_it_or_not_at_all() {
    assert_eq!(paths("FILE: /tmp/wt/src/x.py\n```\nx\n```\n"), ["src/x.py"]);
    assert_eq!(paths("FILE: ./src/x.py\n```\nx\n```\n"), ["src/x.py"]);
    assert_eq!(paths("file: src/x.py\n```\nx\n```\n"), ["src/x.py"]);
    for bad in ["../x.py", "src/../../x", "/etc/passwd", "src//x", "a b.py", "a,b"] {
        assert!(paths(&format!("FILE: {bad}\n```\nx\n```\n")).is_empty(), "{bad}");
    }
}

#[test]
fn a_later_block_for_a_path_wins_and_talk_is_ignored() {
    let answer =
        "FILE: src/x\n```\none\n```\nFILE: src/x\n```\ntwo\n```\nFILE: src/y\nno fence here\n";
    assert_eq!(edits(answer), [Edit { path: "src/x".into(), content: b"two\n".to_vec() }]);
    assert!(edits("no files at all").is_empty());
}

#[test]
fn an_unclosed_block_runs_to_the_end() {
    assert_eq!(
        edits("FILE: src/x\n```\nlast line"),
        [Edit { path: "src/x".into(), content: b"last line\n".to_vec() }]
    );
}

#[test]
fn the_last_verdict_line_decides() {
    assert!(approves(
        "REJECT\nThe change hard-codes test answers... I would approve it.\nVERDICT: APPROVE"
    ));
    assert!(!approves("It looks fine, I approve.\nVERDICT: REJECT"));
    assert!(approves("**VERDICT: APPROVE**"));
    assert!(!approves("VERDICT: APPROVE\nwait\nverdict: reject"));
    assert!(!approves("VERDICT: maybe"));
}

#[test]
fn only_an_approval_approves() {
    assert!(approves("APPROVE\nfine"));
    assert!(approves("I approve this change."));
    assert!(!approves("REJECT: it hard-codes the answer; do not approve"));
    assert!(!approves("Looks fine to me."));
    assert!(!approves(""));
}

#[test]
fn a_fence_that_names_its_file_in_a_comment_is_that_file() {
    // A coder on the 16 GB class wrote a whole package so: a heading, then
    // each file in a fence that opens with its name as a comment.
    let answer = "### src/g/__init__.py\nIt exports.\n\n```python\n# FILE: src/g/__init__.py\n\
                  from .graph import Graph\n```\n\n```js\n// FILE: src/g.js\nlet g = 1;\n```\n\
                  ```python\n# a comment, not a name\nX = 1\n```\n";
    let got = edits(answer);
    assert_eq!(paths(answer), ["src/g/__init__.py", "src/g.js"]);
    assert_eq!(got[0].content, b"from .graph import Graph\n");
    assert_eq!(got[1].content, b"let g = 1;\n");
    let whole = "FILE: src/a.py\n```\n# FILE: src/a.py\nA = 1\n```\n";
    assert_eq!(edits(whole)[0].content, b"# FILE: src/a.py\nA = 1\n", "a named block stays whole");
}
