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

//! `LIST_CHILDREN` through the handler and the gates (`capsule_vfs`
//! `handlers/list.rs`, `fs_gate/rooted.rs`, `fs_gate/tool_tree.rs`). A whole-path
//! LIST of a run directory past `MAX_LIST_BYTES` came back full, and the C
//! library narrowed it by appending one character after another, as for the
//! string prefix LIST once took: `<dir>/.` lists the same directory again,
//! then `<dir>/..` climbs out of it, which the root gate of a rooted caller
//! refuses with `EACCES` (`refuse.rs` `refusal`). The children come instead a
//! page at a time, served to the run in its own root and to no one else.

use super::super::guard_tests::pair;
use super::super::list::list;
use super::super::rooted::within;
use super::super::tool_tree_tests::{served, A, CHILD_A, DEAD, HOLDER, RUN_A, UNROOTED};
use super::listed;
use crate::files_fixture::PID;
use crate::protocol::{Request, EINVAL, HDR_LEN, LIST_CHILDREN, MAX_LIST_BYTES, OP_LIST};
use crate::store::unit_tests::children_tests::{names, vendor, V};
use crate::store::Store;

/// The reply of a LIST of `dir` with `tail` after the path, from PID.
fn raw(s: &mut Store, dir: &str, tail: &[u8]) -> Result<Vec<String>, i32> {
    let payload = [&PID.to_le_bytes()[..], &pair(dir), tail].concat();
    let req = Request { op: OP_LIST, flags: 0, request_id: 1, payload: &payload };
    let rx = list(s, req, PID, || crate::store::CallerRoot::Unrooted);
    let status = rx.get(HDR_LEN..HDR_LEN + 4).and_then(|b| b.try_into().ok());
    match status.map(i32::from_le_bytes) {
        Some(0) => Ok(names(&rx[HDR_LEN + 4..])),
        other => Err(other.unwrap_or(i32::MIN)),
    }
}

/// The children of `after`, as the C library asks for them.
fn children(s: &mut Store, dir: &str, after: Option<&str>) -> Result<Vec<String>, i32> {
    let named = |a: &str| [&[u8::try_from(a.len()).expect("a name")][..], a.as_bytes()].concat();
    raw(s, dir, &[&[LIST_CHILDREN][..], &after.map(named).unwrap_or_default()].concat())
}

#[test]
fn a_full_listing_was_narrowed_out_of_the_run_and_refused() {
    let (mut s, want) = vendor();
    let whole = listed(&mut s, V).expect("listed");
    let bytes: usize = whole.iter().map(|n| n.len() + 1).sum();
    assert!(bytes > MAX_LIST_BYTES as usize - 1 - 255, "full: the C library narrows it");
    let shown = |w: &String| whole.iter().any(|n| n.starts_with(w.trim_end_matches('/')));
    assert!(!want.iter().all(shown), "a whole-path listing past its cap drops children");
    assert_eq!(listed(&mut s, &format!("{V}/.")), Ok(whole), "the first narrowing, the same");
    let climbed = pair(&format!("{V}/.."));
    assert!(!within(OP_LIST, &climbed, A, crate::normalize), "EACCES from the root gate");
    assert!(!served(OP_LIST, &climbed, RUN_A, RUN_A));
    assert_eq!(listed(&mut s, &format!("{V}/..")), Err(EINVAL), "as the handlers refuse it");
}

#[test]
fn the_children_past_one_listing_come_whole_a_page_at_a_time() {
    let (mut s, want) = vendor();
    let (mut got, mut after) = (Vec::new(), None::<String>);
    loop {
        let page = children(&mut s, V, after.as_deref()).expect("children");
        let Some(last) = page.last() else { break };
        after = last.trim_end_matches('/').rsplit('/').next().map(String::from);
        got.extend(page);
        assert!(got.len() <= want.len(), "a child came twice");
    }
    assert_eq!(got, want);
    let late = children(&mut s, V, Some("c0898")).expect("children");
    assert_eq!(late, want[898..], "from after a name that is not stored");
}

#[test]
fn only_the_run_lists_its_children() {
    let rest = [&pair(V)[..], &[LIST_CHILDREN, 4], b"c000"].concat();
    assert!(served(OP_LIST, &rest, RUN_A, RUN_A), "the run, in its own root");
    assert!(served(OP_LIST, &rest, 0, RUN_A), "the client of the kernel, for the run");
    for (sender, pid) in [(UNROOTED, UNROOTED), (CHILD_A, CHILD_A), (HOLDER, HOLDER), (DEAD, DEAD)]
    {
        assert!(!served(OP_LIST, &rest, sender, pid), "pid {pid} lists a run not its own");
    }
    assert!(!served(OP_LIST, &rest, 0, UNROOTED), "nor the client of the kernel for one");
}

#[test]
fn a_children_ask_is_the_one_flag_and_one_name() {
    let (mut s, _) = vendor();
    assert!(raw(&mut s, V, &[LIST_CHILDREN]).is_ok_and(|p| !p.is_empty()));
    let bad: [&[u8]; 6] = [
        &[4],
        &[LIST_CHILDREN | 4],
        &[LIST_CHILDREN, 3, b'a', b'/', b'b'],
        &[LIST_CHILDREN, 2, b'a'],
        &[LIST_CHILDREN, 1, b'a', b'b'],
        &[LIST_CHILDREN, 0],
    ];
    for tail in bad {
        assert_eq!(raw(&mut s, V, tail), Err(EINVAL), "{tail:?}");
    }
}

#[test]
fn no_listing_of_the_root_hands_a_guarded_or_owned_name_to_its_caller() {
    let mut s = Store::new();
    for path in ["/linux-home/k/wallet", "/linux-private/9/key", "/data/wallet.vault", "/docs/a"] {
        s.install_chunk(path, 0, b"x", 0, true).expect("put");
    }
    let kids = children(&mut s, "/", None).expect("children");
    let all = raw(&mut s, "/", &[]).expect("listing");
    assert!(kids.contains(&"/docs/".into()) && all.contains(&"/docs/a".into()));
    let bad: Vec<_> = kids.iter().chain(&all).filter(|n| crate::store::owned::hidden(n)).collect();
    assert!(bad.is_empty(), "{bad:?}");
}
