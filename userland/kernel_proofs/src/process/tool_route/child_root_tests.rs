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

//! The root of a child a tool starts (src/security/local_build/child_root.rs):
//! normalized, then strictly below `<run>/child` of the run of the caller.
//! The run, the child tree and roots that normalize to either are refused,
//! as is any root outside the child tree, so no child is rooted at a run
//! or at a tree, where the reclaim of the runner would meet it.

use super::root_cases::{admitted, refused, step_one, RUN};
use crate::security::local_build::child_root::{child_root, tool_of, CHILD};
use crate::security::local_build::rules::{inside_root, narrow_root, normalize};
use crate::security::local_build::tool_trees::{run_root, trees, TOOL_TREES};

#[test]
fn the_run_the_child_tree_and_roots_normalizing_to_them_are_refused() {
    assert_eq!(RUN, run_root("/tmp/cc", 0xab, 3));
    for root in step_one() {
        assert_eq!(child_root(Some(RUN), root.as_bytes()), None, "{root}");
    }
}

#[test]
fn an_admitted_root_is_given_normalized_and_every_other_is_refused() {
    for (asked, want) in admitted() {
        let got = child_root(Some(RUN), &asked);
        assert_eq!(got.as_deref(), Some(want.as_str()), "{:?}", String::from_utf8_lossy(&asked));
    }
    for asked in refused() {
        let got = child_root(Some(RUN), &asked);
        assert_eq!(got, None, "{:?}", String::from_utf8_lossy(&asked));
    }
}

#[test]
fn a_caller_with_no_root_or_the_whole_store_roots_no_child() {
    for run in [None, Some("/"), Some("//"), Some("/tmp/.."), Some("tmp/cc"), Some("")] {
        for (asked, _) in admitted() {
            assert_eq!(child_root(run, &asked), None, "{run:?}");
        }
        for root in ["/child/k", "/child/x/y"] {
            assert_eq!(child_root(run, root.as_bytes()), None, "{run:?} {root}");
        }
    }
    // The run of the caller is normalized too.
    for run in [format!("{RUN}/"), format!("{RUN}/."), format!("{RUN}/x/..")] {
        for (asked, want) in admitted() {
            assert_eq!(child_root(Some(&run), &asked), Some(want), "{run}");
        }
        for root in step_one() {
            assert_eq!(child_root(Some(&run), root.as_bytes()), None, "{run} {root}");
        }
    }
}

#[test]
fn every_admitted_root_lies_strictly_inside_and_the_later_check_agrees() {
    for (asked, _) in admitted() {
        let r = child_root(Some(RUN), &asked).expect("admitted");
        assert_eq!(normalize(&r).as_deref(), Some(r.as_str()));
        assert!(r.starts_with(&format!("{RUN}{CHILD}/")), "{r}");
        assert!(inside_root(RUN, &r) && r != RUN);
        let below = r.strip_prefix(RUN).expect("below the run");
        assert!(below.split('/').filter(|c| !c.is_empty()).count() >= 2, "{r}");
        for t in TOOL_TREES {
            assert_ne!(r, t.tree);
            for n in 0..8 {
                assert_ne!(r, run_root(t.tree, 0xab, n));
            }
        }
        // local_child::start holds the root again by narrow_root.
        assert_eq!(narrow_root(Some(RUN), &r, trees()), Some(r.clone()));
    }
}

#[test]
fn every_tree_and_run_holds_the_same_rule() {
    for t in TOOL_TREES {
        for n in 0..4 {
            let run = run_root(t.tree, 0x1234, n);
            for tail in ["", "/child", "/child/.", "/child/k/..", "/childx/k", "/tool/x"] {
                assert_eq!(child_root(Some(&run), format!("{run}{tail}").as_bytes()), None);
            }
            let kid = format!("{run}/child/0");
            assert_eq!(child_root(Some(&run), kid.as_bytes()), Some(kid.clone()));
            // A sibling run, or a run of another tree, is outside.
            let other = run_root(t.tree, 0x1234, n + 1);
            assert_eq!(child_root(Some(&other), kid.as_bytes()), None, "{kid} {other}");
        }
    }
}

#[test]
fn the_tool_of_a_run_is_the_tree_it_lies_strictly_below() {
    for t in TOOL_TREES {
        assert_eq!(tool_of(&run_root(t.tree, 0xab, 3)), Some(t));
        assert_eq!(tool_of(&format!("{}/x/y", t.tree)), Some(t));
        assert_eq!(tool_of(t.tree), None, "a tree is no run");
        assert_eq!(tool_of(&format!("{}/", t.tree)), None);
        assert_eq!(tool_of(&format!("{}x/a", t.tree)), None);
    }
    for path in ["/tmp/ccx/a", "/tmp", "/", "", "/tmp/c", "tmp/cc/a"] {
        assert_eq!(tool_of(path), None, "{path}");
    }
}
