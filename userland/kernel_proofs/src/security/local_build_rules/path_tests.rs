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

//! Where a program this machine built may reach (rules_path.rs).

use super::rules::{inside_root, narrow_root, normalize};
use crate::security::local_build::tool_trees::trees;

#[test]
fn normalize_resolves_dots_and_refuses_climbing_out() {
    assert_eq!(normalize("/a/./b//c/").as_deref(), Some("/a/b/c"));
    assert_eq!(normalize("/a/b/../c").as_deref(), Some("/a/c"));
    assert_eq!(normalize("/").as_deref(), Some("/"));
    assert_eq!(normalize("/a/..").as_deref(), Some("/"));
    assert_eq!(normalize("/.."), None);
    assert_eq!(normalize("/a/../.."), None);
    assert_eq!(normalize("relative/path"), None);
    assert_eq!(normalize(""), None);
}

#[test]
fn inside_root_goes_by_whole_components() {
    assert!(inside_root("/ws/a", "/ws/a"));
    assert!(inside_root("/ws/a", "/ws/a/b/c"));
    assert!(!inside_root("/ws/a", "/ws/ab"));
    assert!(!inside_root("/ws/a", "/ws"));
    assert!(!inside_root("/ws/a", "/other"));
    assert!(inside_root("/", "/anything/at/all"));
}

#[test]
fn a_path_that_climbs_out_never_reaches_inside() {
    for raw in ["/ws/a/../b", "/ws/a/../../etc", "/ws/a/./../ab/x"] {
        let inside = normalize(raw).is_some_and(|p| inside_root("/ws/a", &p));
        assert!(!inside, "{raw}");
    }
    let inside = normalize("/ws/a/x/../y").is_some_and(|p| inside_root("/ws/a", &p));
    assert!(inside);
}

#[test]
fn a_root_only_ever_narrows() {
    assert_eq!(narrow_root(None, "/ws/a", trees()).as_deref(), Some("/ws/a"));
    assert_eq!(narrow_root(Some("/ws"), "/ws/a", trees()).as_deref(), Some("/ws/a"));
    assert_eq!(narrow_root(Some("/ws"), "/ws/../etc", trees()), None);
    assert_eq!(narrow_root(Some("/ws/a"), "/ws", trees()), None);
    assert_eq!(narrow_root(Some("/ws/a"), "/ws/ab", trees()), None);
    assert_eq!(narrow_root(Some("/ws/a"), "relative", trees()), None);
    // Whatever is asked, a granted root lies inside the parent's.
    for asked in ["/ws/a/b", "/ws/a", "/ws", "/", "/ws/a/../b", "/ws/ab/c"] {
        if let Some(r) = narrow_root(Some("/ws/a"), asked, trees()) {
            assert!(inside_root("/ws/a", &r), "{asked} gave {r}");
        }
    }
}
