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
//! kernel prints first, the root last, and no admitted root holds a byte
//! that is not printable ASCII, a space or `=`: it forges no field or line.

use super::root_cases::{admitted, FORGED, RUN};
use crate::security::local_build::child_root::child_root;
use crate::security::local_build::tool_again::tool_line;
use crate::security::local_build::tool_trees::{tree_of_name, TOOL_TREES};

const SHORT: &str = "0123456789abcdef";

fn line(root: &str) -> String {
    let tree = tree_of_name("tool.cc-test").expect("cc-test");
    tool_line(tree, 7, SHORT, 0x3, None, root)
}

#[test]
fn the_line_of_a_root_is_exact() {
    let root = format!("{RUN}/child/k");
    let want = format!("[TOOL-START] tool=cc-test pid=7 measurement={SHORT} caps=0x3 root={root}");
    assert_eq!(line(&root), want);
    for t in TOOL_TREES {
        let got = tool_line(t, 1, SHORT, 0, None, "/r");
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
fn a_root_that_reads_like_fields_is_refused() {
    assert_eq!(child_root(Some(RUN), FORGED.as_bytes()), None);
    for (asked, _) in admitted() {
        let root = child_root(Some(RUN), &asked).expect("admitted");
        assert!(root.bytes().all(|b| b.is_ascii_graphic() && b != b'='), "{root}");
        let text = line(&root);
        assert_eq!(text.split(' ').count(), 6, "{text}");
        let (fields, tail) = text.split_once(" root=").expect("a root field");
        assert_eq!(tail, root);
        assert_eq!(fields, line("/r").strip_suffix(" root=/r").expect("the plain line"));
    }
}

#[test]
fn a_named_start_prints_its_image_before_the_root() {
    let tree = tree_of_name("tool.go-test").expect("go-test");
    let root = format!("{RUN}/child/build");
    let got = tool_line(tree, 7, SHORT, 0x59, Some("compile"), &root);
    let want = "[TOOL-START] tool=go-test pid=7 measurement=0123456789abcdef caps=0x59";
    assert_eq!(got, format!("{want} image=compile root={root}"));
    assert_eq!(tool_line(tree, 7, SHORT, 0x59, None, &root), format!("{want} root={root}"));
}
