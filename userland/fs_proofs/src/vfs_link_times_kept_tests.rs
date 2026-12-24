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

//! What a link keeps of its times: the NOFOLLOW stat shows them, no
//! readlink or stat moves them, SETTIMES that follows sets the named file
//! and leaves them, a rename moves them with the link, and dispatch
//! hands SETTIMES the one answer of the request.

use super::tests::pair;
use super::times_tests::{linked, send, times, MAKER, SET, T};
use crate::protocol::{Request, HDR_LEN, OP_READLINK, OP_SETTIMES, OP_STAT, REQ_NOFOLLOW};
use crate::server::stat::stat;
use crate::store::Times;

const DISPATCH: &str = include_str!("../../capsule_vfs/src/server/dispatch.rs");

#[test]
fn the_nofollow_stat_shows_them_and_no_read_moves_them() {
    let mut s = linked();
    let born = times(&s, "/tmp/l").born;
    assert_eq!(times(&s, "/tmp/l"), Times { accessed: born, modified: born, born }, "a new link");
    send(&mut s, SET, (MAKER, MAKER), "/tmp/l", T);
    let payload = [&MAKER.to_le_bytes()[..], &pair("/tmp/l")].concat();
    let rx = stat(
        &mut s,
        Request { op: OP_STAT, flags: REQ_NOFOLLOW, request_id: 1, payload: &payload },
        MAKER,
    );
    let word =
        |at: usize| u64::from_le_bytes(rx[HDR_LEN + 4 + at..][..8].try_into().expect("a word"));
    assert_eq!((word(12), word(20), word(28)), (2_000, 1_000, born), "modified, accessed, born");
    assert_eq!(send(&mut s, (OP_READLINK, 0), (MAKER, MAKER), "/tmp/l", T).0, 0);
    assert_eq!(send(&mut s, (OP_STAT, REQ_NOFOLLOW), (MAKER, MAKER), "/tmp/l", T).0, 0);
    assert_eq!(times(&s, "/tmp/l"), Times { accessed: 1_000, modified: 2_000, born });
}

#[test]
fn without_nofollow_the_named_file_is_set_and_a_moved_link_keeps_its_times() {
    let mut s = linked();
    let link = times(&s, "/tmp/l");
    assert_eq!(send(&mut s, (OP_SETTIMES, 0), (MAKER, MAKER), "/tmp/l", T).0, 0);
    assert_eq!(s.times("/tmp/f").map(|t| (t.accessed, t.modified)), Ok((1_000, 2_000)));
    assert_eq!(times(&s, "/tmp/l"), link, "the link itself");
    send(&mut s, SET, (MAKER, MAKER), "/tmp/l", [5_000, 6_000]);
    s.rename("/tmp/l", "/tmp/m").expect("the rename");
    assert_eq!(times(&s, "/tmp/m"), Times { accessed: 5_000, modified: 6_000, born: link.born });
}

#[test]
fn dispatch_hands_settimes_the_one_answer_of_the_request() {
    assert!(DISPATCH.contains("        OP_SETTIMES => handlers::settimes(store, req, sender_pid, || root.get().clone()),\n"));
}
