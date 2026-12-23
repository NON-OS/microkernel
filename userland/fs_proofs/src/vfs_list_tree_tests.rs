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

//! A listing names a directory (capsule_vfs/src/server/handlers/list.rs,
//! store/fdtable/query.rs): its prefix normalized as every other handler
//! reads a path, and its names matched by whole component. A caller the
//! gate serves at its own root, a run named `.1`, lists no name of a run
//! named `.10`, nor a child `w1` one of a child `w10`; outside the trees a
//! listing of `/docs` holds no `/docs2`. And the tool gate refuses sender 0
//! a path that climbs through `..`, though it lands inside the root.

use super::guard_tests::pair;
use super::list::list;
use super::tool_tree::tool_served;
use super::tool_tree_tests::{served, A, RUN_A};
use crate::files_fixture::{put, PID};
use crate::protocol::{Request, EINVAL, HDR_LEN, OP_LIST, OP_OPEN};
use crate::store::Store;

#[path = "vfs_children_tests.rs"]
mod children_tests;
#[path = "vfs_list_links_tests.rs"]
mod links_tests;

const A10: &str = "/tmp/cc/00000000000000aa.10";

/// The names vfs lists for `prefix`, or the status it refuses it with.
pub(super) fn listed(s: &mut Store, prefix: &str) -> Result<Vec<String>, i32> {
    let payload = [&PID.to_le_bytes()[..], &[prefix.len() as u8], prefix.as_bytes()].concat();
    let req = Request { op: OP_LIST, flags: 0, request_id: 1, payload: &payload };
    let rx = list(s, req, PID, || crate::store::CallerRoot::Unrooted);
    let status = rx.get(HDR_LEN..HDR_LEN + 4).and_then(|b| b.try_into().ok());
    match status.map(i32::from_le_bytes) {
        Some(0) => Ok(names(&rx[HDR_LEN + 4..])),
        other => Err(other.unwrap_or(i32::MIN)),
    }
}

fn names(mut raw: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    while let Some((&n, rest)) = raw.split_first() {
        let (name, tail) = rest.split_at(usize::from(n).min(rest.len()));
        out.push(String::from_utf8_lossy(name).into_owned());
        raw = tail;
    }
    out
}

pub(super) fn store(dirs: &[&str], files: &[&str]) -> Store {
    let mut s = Store::new();
    for d in dirs {
        s.mkdir(d, PID).expect("mkdir");
    }
    for f in files {
        put(&mut s, f, b"x");
    }
    s
}

#[test]
fn a_run_named_1_lists_no_name_of_the_run_named_10_beside_it() {
    let (w1, w10) = (format!("{A}/w1"), format!("{A}/w10"));
    let (f1, f10) = (format!("{A}/f"), format!("{A10}/f"));
    let mut s = store(&["/tmp", "/tmp/cc", A, A10, &w1, &w10], &[&f1, &f10]);
    assert!(served(OP_LIST, &pair(A), RUN_A, RUN_A), "the gate serves the run its own root");
    for prefix in [A.to_string(), format!("{A}/"), format!("{A}//.")] {
        let got = listed(&mut s, &prefix).expect("listed");
        assert!(got.contains(&f1), "{prefix}: {got:?}");
        assert!(!got.iter().any(|n| n.starts_with(A10)), "{prefix} lists the run .10: {got:?}");
        assert!(!got.contains(&format!("{A}/")), "{prefix} lists the directory itself");
    }
    assert!(listed(&mut s, A10).expect("listed").contains(&f10));
}

#[test]
fn a_child_w1_lists_no_name_of_the_child_w10_beside_it() {
    let (w1, w10) = (format!("{A}/w1"), format!("{A}/w10"));
    let (x1, x10) = (format!("{w1}/x"), format!("{w10}/x"));
    let mut s = store(&["/tmp", "/tmp/cc", A, &w1, &w10], &[&x1, &x10]);
    assert_eq!(listed(&mut s, &w1), Ok(vec![x1]));
    let parent = listed(&mut s, A).expect("listed");
    assert!(parent.contains(&format!("{w1}/")) && parent.contains(&x10), "{parent:?}");
}

#[test]
fn outside_the_trees_a_listing_names_its_directory_and_no_sibling() {
    let mut s = store(&["/docs", "/docs2"], &["/docs/a", "/docs2/b"]);
    for prefix in ["/docs", "/docs/", "docs", "/./docs//"] {
        assert_eq!(listed(&mut s, prefix), Ok(vec!["/docs/a".to_string()]), "{prefix}");
    }
    assert_eq!(listed(&mut s, "/do"), Ok(vec![]), "a name that only begins so is no directory");
    assert_eq!(listed(&mut s, "/docs/../docs2"), Err(EINVAL), "as the other handlers refuse it");
    let root = listed(&mut s, "/").expect("listed");
    for name in ["/docs/", "/docs/a", "/docs2/", "/docs2/b"] {
        assert!(root.contains(&name.to_string()), "{name} in {root:?}");
    }
}

#[test]
fn sender_0_is_refused_a_path_through_dotdot_into_a_tool_tree() {
    let root = |_: u32| Some(String::from(A));
    let ask = |path: &str| {
        let payload = [&RUN_A.to_le_bytes()[..], &pair(path)].concat();
        tool_served(OP_OPEN, &payload, 0, crate::normalize, root)
    };
    assert!(ask(&format!("{A}/f")), "its own root, named plainly");
    let into_own = format!("/tmp/x/..{}/f", &A[4..]);
    for path in ["/tmp/x/../cc/y", &into_own, &format!("{A}/w/../f")] {
        assert!(!ask(path), "{path}");
    }
}
