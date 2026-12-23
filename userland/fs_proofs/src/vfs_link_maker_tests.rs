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

//! The links of one process against every other: only the maker moves,
//! replaces, removes or looks at one, and a forged payload pid is refused
//! before any link is looked at.

use super::tests::{linked, refused, walk_as};
use crate::files_fixture::PID;
use crate::protocol::{EACCES, OP_OPEN, OP_RENAME, OP_RMDIR, OP_STAT, OP_UNLINK, REQ_NOFOLLOW};
use crate::store::CallerRoot::Unrooted;

#[test]
fn only_its_maker_moves_or_looks_at_a_link() {
    let mut s = linked();
    s.make_link("/tmp/d/m", "/x", PID, &Unrooted).unwrap();
    let other = Ok(PID + 1);
    assert_eq!(walk_as(&s, other, OP_STAT, REQ_NOFOLLOW, &["/tmp/l"]), Err(EACCES));
    assert_eq!(walk_as(&s, other, OP_RENAME, 0, &["/tmp/l", "/tmp/m"]), Err(EACCES));
    assert_eq!(walk_as(&s, other, OP_RENAME, 0, &["/tmp/d", "/tmp/e"]), Err(EACCES));
    assert_eq!(walk_as(&s, other, OP_RENAME, 0, &["/tmp/e", "/tmp/l"]), Err(EACCES));
    assert_eq!(walk_as(&s, other, OP_OPEN, 0, &["/tmp/l"]), Err(EACCES), "followed by its maker");
    assert_eq!(walk_as(&s, other, OP_STAT, 0, &["/tmp/d"]), Ok(None), "a directory of links");
    assert_eq!(refused(&s, OP_RENAME, 0, &["/tmp/d", "/tmp/e"]), None);
}

#[test]
fn a_payload_pid_that_is_not_the_sender_is_refused_before_any_link() {
    let s = linked();
    assert_eq!(walk_as(&s, Err(EACCES), OP_OPEN, 0, &["/tmp/l"]), Err(EACCES));
    assert_eq!(walk_as(&s, Err(EACCES), OP_UNLINK, 0, &["/tmp/l"]), Err(EACCES));
}

#[test]
fn a_link_planted_in_a_tree_never_locks_it_from_removal() {
    let mut s = linked();
    s.make_link("/tmp/d/planted", "/x", PID + 1, &Unrooted).unwrap();
    assert_eq!(refused(&s, OP_UNLINK, 0, &["/tmp/d/planted"]), None);
    assert_eq!(refused(&s, OP_RMDIR, 0, &["/tmp/d"]), None);
    assert_eq!(s.rmdir("/tmp/d", true), Ok(()));
    assert_eq!(s.link_at("/tmp/d/planted"), None);
}
