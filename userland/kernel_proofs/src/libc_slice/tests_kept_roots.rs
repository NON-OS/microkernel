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

//! The kept release roots as the kernel is asked for them: op 14 with the
//! address and length of the bytes, or 0 and 0 for none, op 15 with the generation written and the
//! buffer, and each answer read back as the kernel gave it.

use super::slice::kept_roots::*;
use super::syscall::*;

#[test]
fn a_restore_hands_the_list_or_none_to_op_fourteen() {
    let list = [5u8; KEPT_ROOTS_LEN];
    answer(2);
    assert_eq!(mk_restore_release_roots(Some(&list)), Ok(2));
    let sent = [14, list.as_ptr() as u64, KEPT_ROOTS_LEN as u64, 0, 0, 0];
    assert_eq!(last(), (N_MK_WORKBENCH_CONSENT, sent));
    let short = [5u8; 3];
    let _ = mk_restore_release_roots(Some(&short));
    assert_eq!(last().1[2], 3, "the length is not passed as read");
    answer(0);
    assert_eq!(mk_restore_release_roots(None), Ok(0));
    assert_eq!(last().1, [14, 0, 0, 0, 0, 0], "no file is not sent as 0 and 0");
    answer(-13);
    assert_eq!(mk_restore_release_roots(Some(&list)), Err(-13));
    answer(0);
}

#[test]
fn a_read_asks_op_fifteen_and_takes_the_generation_after_the_list() {
    let mut out = [0u8; KEPT_READ_LEN];
    answer(0);
    assert_eq!(mk_read_kept_roots(6, &mut out), Ok(None));
    assert_eq!(last(), (N_MK_WORKBENCH_CONSENT, [15, 6, out.as_ptr() as u64, 0, 0, 0]));
    let mut kernel = vec![9u8; KEPT_ROOTS_LEN];
    kernel.extend_from_slice(&7u64.to_le_bytes());
    writes(vec![(2, kernel)]);
    answer(1);
    assert_eq!(mk_read_kept_roots(6, &mut out), Ok(Some(7)));
    assert!(out[..KEPT_ROOTS_LEN].iter().all(|b| *b == 9), "the list not where it was read");
    assert_eq!(generation_of(&out), 7);
    writes(vec![]);
    answer(-14);
    assert_eq!(mk_read_kept_roots(6, &mut out), Err(-14));
    answer(0);
}
