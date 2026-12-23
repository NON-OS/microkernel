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

//! An installer reads the two toolchain calls as the kernel answers them
//! (src/fs/toolchains): a read is whole or it failed, a short answer is
//! EIO and never a partial copy, EAGAIN alone is asked again, and a
//! listing is a bundle, the end of the list, or the errno of the call.

use nonos_disk::{list_answer, read_answer, Listed, ReadAnswer, EAGAIN, LISTED_LEN};

#[test]
fn a_read_is_whole_or_failed() {
    assert_eq!(read_answer(4096, 4096), ReadAnswer::Whole);
    assert_eq!(read_answer(4095, 4096), ReadAnswer::Failed(-5));
    assert_eq!(read_answer(4097, 4096), ReadAnswer::Failed(-5));
    assert_eq!(read_answer(0, 4096), ReadAnswer::Failed(-5));
    assert_eq!(read_answer(-74, 4096), ReadAnswer::Failed(-74));
    assert_eq!(read_answer(-22, 4096), ReadAnswer::Failed(-22));
}

#[test]
fn only_eagain_is_asked_again() {
    assert_eq!(read_answer(EAGAIN, 4096), ReadAnswer::Again);
    assert_eq!(EAGAIN, -11);
    assert_eq!(read_answer(-1, 4096), ReadAnswer::Failed(-1));
}

#[test]
fn a_listing_is_a_bundle_the_end_or_the_errno() {
    let mut raw = [0u8; LISTED_LEN];
    raw[..2].copy_from_slice(b"go");
    raw[32..64].copy_from_slice(&[7; 32]);
    raw[64..].copy_from_slice(&5000u64.to_le_bytes());
    let mut name = [0u8; 32];
    name[..2].copy_from_slice(b"go");
    let want = Listed { name, root: [7; 32], body_len: 5000 };
    assert_eq!(list_answer(0, &raw), Ok(Some(want)));
    assert_eq!(list_answer(-2, &raw), Ok(None));
    assert_eq!(list_answer(-1, &raw), Err(-1));
    assert_eq!(list_answer(-5, &raw), Err(-5));
    assert_eq!(list_answer(72, &raw), Err(-5));
}
