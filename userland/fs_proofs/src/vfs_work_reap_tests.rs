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

//! The reap of work roots (ADR 0024, the work page, decision 5): every
//! `t.<T>.*` root of a tree with a bundle goes, whole, at the reap after
//! pid T has ended, and a write after that goes at the next; the root of a
//! live starter, a run root and a tree with no bundle stay.

use core::cell::Cell;

use super::{ROOT, T, TABLE, WORK};
use crate::store::owned::work_root;
use crate::store::{OpenMode, Store};

const DEAD: u32 = 31;
const LIVE: u32 = 32;
const GONE: &str = "/tmp/tc/cargo/t.31.abcdefghij-01234";
const KEPT: &str = "/tmp/tc/cargo/t.32.abcdefghij-01234";

fn put(s: &mut Store, path: &str, pid: u32) {
    let fd = s.open(path, pid, OpenMode::CREATE).expect("opens");
    s.write(fd, pid, b"bytes").expect("writes");
}

fn there(s: &Store, path: &str) -> bool {
    s.stat(path).is_ok()
}

fn laid() -> Store {
    let mut s = Store::new();
    for (root, pid) in [(GONE, DEAD), (KEPT, LIVE)] {
        s.mkdir_all(&format!("{root}/work"), pid).expect("work");
        put(&mut s, &format!("{root}/work/a.c"), pid);
        put(&mut s, &format!("{root}/out.o"), pid);
    }
    s.mkdir_all("/tmp/tc/cargo/00000000000000aa.1", DEAD).expect("run");
    put(&mut s, "/tmp/tc/cargo/00000000000000aa.1/f", DEAD);
    s.mkdir_all("/tmp/cc/t.31.abcdefghij-01234", DEAD).expect("cc");
    s
}

#[test]
fn an_ended_starter_leaves_no_root_and_a_late_write_goes_next() {
    let mut s = laid();
    let asked = Cell::new(0u32);
    let alive = |pid: u32| {
        asked.set(asked.get().saturating_add(u32::from(pid == DEAD)));
        pid != DEAD
    };
    assert!(s.drop_work_of_ended(TABLE, alive) >= 4);
    assert_eq!(asked.get(), 1, "the kernel is asked once a pid");
    for path in
        [GONE, &format!("{GONE}/work")[..], &format!("{GONE}/work/a.c"), &format!("{GONE}/out.o")]
    {
        assert!(!there(&s, path), "{path}");
    }
    for path in [
        &format!("{KEPT}/work/a.c")[..],
        "/tmp/tc/cargo/00000000000000aa.1/f",
        "/tmp/cc/t.31.abcdefghij-01234",
        "/tmp/tc/cargo",
    ] {
        assert!(there(&s, path), "{path}");
    }
    s.mkdir_all(&format!("{GONE}/work"), LIVE).expect("late");
    put(&mut s, &format!("{GONE}/work/late"), LIVE);
    assert!(s.drop_work_of_ended(TABLE, |pid| pid != DEAD) >= 1);
    assert!(!there(&s, &format!("{GONE}/work/late")));
}

#[test]
fn with_every_bundle_none_the_reap_takes_nothing_and_runs_each_reap() {
    let mut s = laid();
    assert_eq!(s.drop_work_of_ended(&crate::store::owned::TREES, |_| false), 0);
    assert!(there(&s, &format!("{GONE}/work/a.c")));
    let reap = include_str!("../../capsule_vfs/src/server/reap.rs");
    let now = &reap[reap.find("fn reap_now").expect("reap_now")..];
    let now = &now[..now.find("\n}").expect("end")];
    assert!(now.contains("store.drop_work_of_ended(&crate::store::owned::TREES, alive)"));
}

#[test]
fn a_work_root_is_read_by_one_rule() {
    let at = |p: &str| work_root(p, TABLE).map(|r| (r.root.len(), r.pid));
    assert_eq!(at(&format!("{WORK}/x")), Some((ROOT.len(), T)));
    assert_eq!(at(ROOT), Some((ROOT.len(), T)));
    for bad in [
        "t.031.abcdefghij-01234",
        "t.0.abcdefghij-01234",
        "t.31.abcdefghij-0123",
        "t.31.Abcdefghij-01234",
        "t.4294967296.abcdefghij-01234",
        "t.31.abcdefghij-01234x",
        "t.+31.abcdefghij-01234",
    ] {
        assert_eq!(at(&format!("/tmp/tc/cargo/{bad}")), None, "{bad}");
    }
    assert_eq!(at("/tmp/cc/t.31.abcdefghij-01234"), None, "a tree with no bundle");
}
