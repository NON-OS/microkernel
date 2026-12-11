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

//! Names on the wire: at most 255 bytes, and compression pointers read only
//! when they lead back through earlier names.

use alloc::vec::Vec;

use super::{answer_v4, name, record, response, A, QNAME};
use crate::dns::{first_address, HDR_LEN};

/// A name is at most 255 bytes on the wire (RFC 1035 3.1); a longer one is
/// not a name.
#[test]
fn a_name_longer_than_255_bytes_is_refused() {
    let long: Vec<&str> =
        (0..5).map(|_| "a123456789b123456789c123456789d123456789e123456789f1234567").collect();
    let qname = long.join(".");
    assert!(name(&qname).len() > 255);
    let mut m = response(&qname, A, 1);
    record(&mut m, &QNAME, A, 60, &[1, 1, 1, 1]);
    assert!(first_address(&m).is_err());
}

/*
 * Compression pointers lead only backwards, each to before where the run of
 * labels it ends began, so no chain of them can come round again. A pointer
 * back into its own name, at itself or forward is refused.
 */
#[test]
fn pointers_that_do_not_lead_back_are_refused() {
    let base = response("example.com", A, 1);
    let at = base.len() as u8;
    // "x" then a pointer back to the "x": a loop through a label.
    let looped = [1, b'x', 0xC0, at];
    // A pointer to itself, and one to just past itself.
    let own = [0xC0, at];
    let forward = [0xC0, at + 2, 0];
    for owner in [&looped[..], &own[..], &forward[..]] {
        let mut m = base.clone();
        record(&mut m, owner, A, 60, &[1, 1, 1, 1]);
        assert_eq!(answer_v4(&m), None, "{owner:?}");
    }
}

#[test]
fn a_pointer_chain_back_through_earlier_names_is_read() {
    // Question www.example.com; the answer owner is "w2" then a pointer to
    // the "example.com" inside the question: w2.example.com, not the qname.
    let mut m = response("www.example.com", A, 2);
    let example_at = (HDR_LEN + 4) as u8;
    record(&mut m, &[2, b'w', b'2', 0xC0, example_at], A, 60, &[2, 2, 2, 2]);
    record(&mut m, &QNAME, A, 60, &[3, 3, 3, 3]);
    assert_eq!(answer_v4(&m), Some([3, 3, 3, 3]), "w2.example.com is another name");
}
