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

//! LIST_LINKS through the list handler and the store: a link is marked
//! with a NUL to its maker alone, and only when asked, so a reader that
//! knows no mark gets the listing it always got.

use super::super::list::list;
use super::{names, store};
use crate::files_fixture::{put, PID};
use crate::protocol::{Request, EINVAL, HDR_LEN, LIST_CHILDREN, LIST_LINKS, OP_LIST};
use crate::store::{CallerRoot::Unrooted, Store};

#[path = "vfs_list_toolchains_tests.rs"]
mod toolchains_tests;

const OTHER: u32 = PID + 1;

fn ask(s: &mut Store, pid: u32, dir: &str, tail: &[u8]) -> Result<Vec<String>, i32> {
    let dir = [&[u8::try_from(dir.len()).expect("a path")][..], dir.as_bytes()].concat();
    let payload = [&pid.to_le_bytes()[..], &dir, tail].concat();
    let req = Request { op: OP_LIST, flags: 0, request_id: 1, payload: &payload };
    let rx = list(s, req, pid, || Unrooted);
    let status = rx.get(HDR_LEN..HDR_LEN + 4).and_then(|b| b.try_into().ok());
    match status.map(i32::from_le_bytes) {
        Some(0) => Ok(names(&rx[HDR_LEN + 4..])),
        other => Err(other.unwrap_or(i32::MIN)),
    }
}

/// /tmp/l by PID and /tmp/d/m by OTHER, beside a file and a directory.
fn linked() -> Store {
    let mut s = store(&["/tmp", "/tmp/d"], &["/tmp/f"]);
    s.make_link("/tmp/l", "/tmp/f", PID, &Unrooted).expect("link");
    s.make_link("/tmp/d/m", "/tmp/f", OTHER, &Unrooted).expect("link");
    s
}

#[test]
fn a_links_listing_marks_each_link_to_its_maker_alone() {
    let mut s = linked();
    let all = ask(&mut s, PID, "/tmp", &[LIST_LINKS]).expect("listing");
    for want in ["/tmp/d/", "/tmp/f", "/tmp/l\0", "/tmp/d/m"] {
        assert!(all.contains(&want.into()), "{want:?} in {all:?}");
    }
    let theirs = ask(&mut s, OTHER, "/tmp", &[LIST_LINKS]).expect("listing");
    assert!(theirs.contains(&"/tmp/l".into()) && theirs.contains(&"/tmp/d/m\0".into()));
    let kids = ask(&mut s, PID, "/tmp", &[LIST_CHILDREN | LIST_LINKS]);
    assert_eq!(kids, Ok(vec!["/tmp/d/".into(), "/tmp/f".into(), "/tmp/l\0".into()]));
    let kids = ask(&mut s, OTHER, "/tmp", &[LIST_CHILDREN | LIST_LINKS]);
    assert_eq!(kids, Ok(vec!["/tmp/d/".into(), "/tmp/f".into(), "/tmp/l".into()]));
    let deep = ask(&mut s, OTHER, "/tmp/d", &[LIST_CHILDREN | LIST_LINKS]);
    assert_eq!(deep, Ok(vec!["/tmp/d/m\0".into()]));
}

#[test]
fn unasked_no_listing_marks_a_link_even_to_its_maker() {
    let mut s = linked();
    let all = ask(&mut s, PID, "/tmp", &[]).expect("listing");
    assert!(all.contains(&"/tmp/l".into()) && all.contains(&"/tmp/d/m".into()), "{all:?}");
    assert!(!all.iter().any(|n| n.contains('\0')), "{all:?}");
    let kids = ask(&mut s, PID, "/tmp", &[LIST_CHILDREN]);
    assert_eq!(kids, Ok(vec!["/tmp/d/".into(), "/tmp/f".into(), "/tmp/l".into()]));
}

#[test]
fn a_name_holding_nul_is_left_out_so_none_reads_as_a_link() {
    let mut s = linked();
    put(&mut s, "/tmp/n\0", b"x");
    assert!(ask(&mut s, PID, "/tmp", &[]).expect("listing").contains(&"/tmp/n\0".into()));
    for tail in [&[LIST_LINKS][..], &[LIST_CHILDREN | LIST_LINKS]] {
        let got = ask(&mut s, PID, "/tmp", tail).expect("listing");
        assert!(!got.contains(&"/tmp/n\0".into()), "{tail:?}: {got:?}");
    }
}

#[test]
fn the_links_flag_pages_by_the_bare_name_and_takes_no_name_alone() {
    let mut s = linked();
    let after = ask(&mut s, PID, "/tmp", &[LIST_CHILDREN | LIST_LINKS, 1, b'f']);
    assert_eq!(after, Ok(vec!["/tmp/l\0".into()]));
    let past = ask(&mut s, PID, "/tmp", &[LIST_CHILDREN | LIST_LINKS, 1, b'l']);
    assert_eq!(past, Ok(vec![]));
    for tail in [&[LIST_LINKS, 1, b'f'][..], &[LIST_LINKS | 4], &[0]] {
        assert_eq!(ask(&mut s, PID, "/tmp", tail), Err(EINVAL), "{tail:?}");
    }
}

#[test]
fn a_mark_is_counted_against_the_budget_of_the_page() {
    let mut s = store(&["/tmp"], &[]);
    s.make_link("/tmp/l", "/x", PID, &Unrooted).expect("link");
    assert_eq!(names(&s.children("/tmp", 7, OTHER, None, Some(&Unrooted))), ["/tmp/l"]);
    assert!(s.children("/tmp", 7, PID, None, Some(&Unrooted)).is_empty(), "never cut short");
    assert_eq!(names(&s.children("/tmp", 8, PID, None, Some(&Unrooted))), ["/tmp/l\0"]);
    assert_eq!(names(&s.list("/tmp", 7, OTHER, Some(&Unrooted))), ["/tmp/l"]);
    assert!(s.list("/tmp", 7, PID, Some(&Unrooted)).is_empty());
    assert_eq!(names(&s.list("/tmp", 8, PID, Some(&Unrooted))), ["/tmp/l\0"]);
}
