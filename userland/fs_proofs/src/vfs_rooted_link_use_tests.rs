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

//! L2 of the rooted links, who uses a link (ADR 0006, the use page): a
//! stamped link is followed, read and moved under exactly its stamp, by
//! any pid held there and by no other, the same pid under another root
//! included; it is looked at unfollowed, its length and never its text,
//! by a root that holds its stamp; containment is read one way only.

use super::rooted_link_follow_tests::{walked, FOLLOW};
use super::tests::pair;
use crate::protocol::{Request, EACCES, HDR_LEN, OP_READLINK, OP_RENAME, OP_STAT, REQ_NOFOLLOW};
use crate::server::stat::stat;
use crate::store::CallerRoot::{self, Kernel, Unrooted};
use crate::store::Store;
use crate::tests::rooted_link_store_tests::{at, store, C, D, R};

const LOOK: (u16, u16, u32) = (OP_STAT, REQ_NOFOLLOW, 0);

/// The text of the link `path` leads to for `pid` under `root`: the walk
/// of a readlink, then the store, both asked under that one root.
fn read(s: &Store, pid: u32, root: CallerRoot, path: &str) -> Result<String, i32> {
    let to = walked(s, (OP_READLINK, 0, 0), (pid, root.clone()), &[path])?;
    s.read_link(&to[0], pid, &root).map(String::from).map_err(|_| EACCES)
}

/// `C/l` naming `d/../d` stamped `C` by pid 8, with `C/d` and `C/f`.
fn stamped() -> Store {
    let mut s = store();
    s.mkdir(&format!("{C}/d"), 0).expect("C/d");
    s.install_chunk(&format!("{C}/f"), 0, b"f", 0, true).expect("C/f");
    s.make_link(&format!("{C}/l"), "d/../d", 8, &at(C)).expect("stamped C");
    s
}

#[test]
fn a_stamped_link_is_used_by_any_pid_at_its_stamp_and_by_no_other() {
    let s = stamped();
    let (l, m, d) = (format!("{C}/l"), format!("{C}/m"), format!("{C}/d"));
    for pid in [8, 10] {
        assert_eq!(walked(&s, FOLLOW, (pid, at(C)), &[&l]), Ok(vec![d.clone()]), "pid {pid}");
        assert_eq!(read(&s, pid, at(C), &l), Ok("d/../d".into()), "pid {pid}");
    }
    let others = [(8, at(R)), (9, at(R)), (11, at(D)), (12, Unrooted), (0, Kernel)];
    for (pid, root) in others {
        let who = format!("pid {pid} at {root:?}");
        assert_eq!(walked(&s, FOLLOW, (pid, root.clone()), &[&l]), Err(EACCES), "{who}");
        assert_eq!(read(&s, pid, root.clone(), &l), Err(EACCES), "{who}");
        assert_eq!(walked(&s, (OP_RENAME, 0, 0), (pid, root), &[&l, &m]), Err(EACCES), "{who}");
    }
}

#[test]
fn a_root_that_holds_the_stamp_sees_the_length_and_never_the_text() {
    let mut s = stamped();
    let l = format!("{C}/l");
    for (pid, root) in [(9, at(R)), (8, at(C))] {
        assert_eq!(walked(&s, LOOK, (pid, root), &[&l]), Ok(vec![l.clone()]));
    }
    let payload = [&9u32.to_le_bytes()[..], &pair(&l)].concat();
    let rx = stat(
        &mut s,
        Request { op: OP_STAT, flags: REQ_NOFOLLOW, request_id: 1, payload: &payload },
        9,
    );
    assert_eq!(rx[HDR_LEN..HDR_LEN + 4], [0; 4]);
    let body = &rx[HDR_LEN + 4..];
    assert_eq!(body[..8], 6u64.to_le_bytes(), "the length of `d/../d`");
    assert!(!body.windows(6).any(|w| w == b"d/../d"), "the text never leaves");
    for (pid, root) in [(11, at(D)), (12, Unrooted), (0, Kernel)] {
        assert_eq!(walked(&s, LOOK, (pid, root.clone()), &[&l]), Err(EACCES), "{root:?}");
    }
}

#[test]
fn a_link_of_the_run_in_a_child_is_the_child_to_neither_use_nor_see() {
    let mut s = stamped();
    let (r, here) = (format!("{C}/r"), format!("{C}/here"));
    s.make_link(&r, "f", 9, &at(R)).expect("stamped R in C");
    for op in [FOLLOW, (OP_READLINK, 0, 0), LOOK] {
        assert_eq!(walked(&s, op, (10, at(C)), &[&r]), Err(EACCES), "op {op:?}");
    }
    assert_eq!(read(&s, 10, at(C), &r), Err(EACCES));
    // The tool reads its own link only through a path of its own links.
    s.make_link(&here, ".", 8, &at(C)).expect("C/here");
    assert_eq!(read(&s, 9, at(R), &r), Ok("f".into()));
    assert_eq!(read(&s, 9, at(R), &format!("{here}/r")), Err(EACCES));
}

#[test]
fn a_rename_moves_or_replaces_no_link_of_another_stamp_by_the_same_pid() {
    let mut s = stamped();
    s.make_link(&format!("{C}/d/k"), "../f", 8, &at(C)).expect("a link in C/d");
    let (l, d, f) = (format!("{C}/l"), format!("{C}/d"), format!("{C}/f"));
    let moves = [[l.clone(), format!("{C}/m")], [d, format!("{C}/e")], [f, l]];
    for (pid, root) in [(8, at(R)), (8, at(D)), (8, Unrooted)] {
        for [old, new] in &moves {
            let got = walked(&s, (OP_RENAME, 0, 0), (pid, root.clone()), &[old, new]);
            assert_eq!(got, Err(EACCES), "{old} to {new} by 8 at {root:?}");
        }
    }
    let ok = walked(&s, (OP_RENAME, 0, 0), (8, at(C)), &[&moves[0][0], &moves[0][1]]);
    assert!(ok.is_ok(), "at its stamp it moves: {ok:?}");
}
