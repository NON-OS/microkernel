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
//! The edits a model made to files that exist: each `EDIT: <path>` line
//! An EDIT block written as a unified diff is read as its `@@` hunks, each
//! a search of its context and `-` lines and a replace of its context and
//! `+` lines, applied only where those lines occur once.

use agent_forge::agents::{patched, patches, Patch};

/// The file 45-message-board wrote in its second attempt, cut to the two
/// handlers that both test the path.
const SERVER: &str = "    def do_POST(self):\n        if self.path == '/messages':\n            \
    self.post()\n\n    def do_GET(self):\n        if self.path == '/messages':\n            \
    query = self.path.split('?')[1]\n            \
    params = dict(param.split('=') for param in query.split('&'))\n            \
    since = int(params.get('since', 0))\n            author = params.get('author')\n";

/// The EDIT block its third attempt wrote for that file, as written.
const DIFF: &str = "EDIT: src/board/server.py\n```\n@@ -35,7 +35,7 @@ def do_GET(self):\n         \
    if self.path == '/messages':\n             query = self.path.split('?')[1]\n             \
    params = dict(param.split('=') for param in query.split('&'))\n\
    -            since = int(params.get('since', 0))\n\
    +            since = int(params.get('since', 0)) if params.get('since') else 0\n             \
    author = params.get('author')\n```\n";

#[test]
fn a_unified_diff_is_its_hunks_and_lands_where_its_lines_are() {
    let got = patches(DIFF);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].path, "src/board/server.py");
    let (search, replace) = &got[0].hunks[0];
    assert!(search.starts_with("        if self.path == '/messages':\n            query"));
    assert!(replace.contains("if params.get('since') else 0\n"), "{replace}");
    let new = patched(SERVER, &got[0].hunks).expect("the hunk names one place");
    assert!(new.contains("since', 0)) if params.get('since') else 0\n            author"));
    assert!(new.starts_with("    def do_POST(self):\n        if self.path == '/messages':\n"));
}

#[test]
fn file_names_marks_and_unmarked_lines_are_read_as_a_patch_tool_does() {
    let answer = "EDIT: src/a.py\n```diff\n--- a/src/a.py\n+++ b/src/a.py\n@@ -1,3 +1,3 @@\n\
        def a():\n-    return 1\n+    return 2\n\\ No newline at end of file\n\n@@ -9 +9 @@\n\
        -B = 1\n+B = 2\n\n```\n";
    let want = Patch {
        path: "src/a.py".into(),
        hunks: vec![
            ("def a():\n    return 1\n".into(), "def a():\n    return 2\n".into()),
            ("B = 1\n".into(), "B = 2\n".into()),
        ],
    };
    assert_eq!(patches(answer), vec![want]);
}

#[test]
fn a_block_of_search_hunks_is_not_read_as_a_diff() {
    let answer = "EDIT: src/a.py\n```\n<<<<<<< SEARCH\n@@ x\n=======\n@@ y\n>>>>>>> REPLACE\n```\n";
    assert_eq!(patches(answer)[0].hunks, vec![("@@ x\n".into(), "@@ y\n".into())]);
}
