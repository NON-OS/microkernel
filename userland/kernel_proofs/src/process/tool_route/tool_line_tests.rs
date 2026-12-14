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

//! The line printed before the start of a tool child
//! (src/security/local_build/tool_again.rs, `tool_line`): every field the
//! kernel prints first, the root last, so a root with a space or `=` in it
//! forges no field, and no admitted root carries a line break.

use super::root_cases::{admitted, FORGED, RUN};
use crate::security::local_build::child_root::child_root;
use crate::security::local_build::tool_again::tool_line;
use crate::security::local_build::tool_trees::{tree_of_name, TOOL_TREES};

const SHORT: &str = "0123456789abcdef";

fn line(root: &str) -> String {
    let tree = tree_of_name("tool.cc-test").expect("cc-test");
    tool_line(tree, 7, SHORT, 0x3, root)
}

#[test]
fn the_line_of_a_root_is_exact() {
    let root = format!("{RUN}/child/k");
    let want = format!("[TOOL-START] tool=cc-test pid=7 measurement={SHORT} caps=0x3 root={root}");
    assert_eq!(line(&root), want);
    for t in TOOL_TREES {
        let got = tool_line(t, 1, SHORT, 0, "/r");
        let name = t.namespace.rsplit('.').next().expect("a name");
        assert!(got.starts_with(&format!("[TOOL-START] tool={name} pid=1 ")), "{got}");
    }
}

#[test]
fn the_root_is_the_last_field() {
    for (asked, _) in admitted() {
        let root = child_root(Some(RUN), &asked).expect("admitted");
        assert!(line(&root).ends_with(&format!(" root={root}")));
        assert!(!line(&root).contains('\n') && !line(&root).contains('\r'));
    }
}

#[test]
fn a_root_that_reads_like_fields_forges_none() {
    assert_eq!(child_root(Some(RUN), FORGED.as_bytes()).as_deref(), Some(FORGED));
    let forged = line(FORGED);
    let (fields, root) = forged.split_once(" root=").expect("a root field");
    assert_eq!(root, FORGED);
    let plain = line("/r");
    assert_eq!(fields, plain.strip_suffix(" root=/r").expect("the plain line"));
    // The first of each field in the whole line is the one the kernel printed.
    let first = |key: &str| forged.split(' ').find_map(|f| f.strip_prefix(key));
    assert_eq!(first("caps="), Some("0x3"));
    assert_eq!(first("measurement="), Some(SHORT));
    assert_eq!(first("tool="), Some("cc-test"));
    assert_eq!(first("pid="), Some("7"));
}
