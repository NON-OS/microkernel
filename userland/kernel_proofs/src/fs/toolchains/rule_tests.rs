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

//! The answer layout and the reader rule of `MkToolchainList`.

use super::rule::{entry, mark_after, may_read, ENTRY_LEN};

#[test]
fn an_answer_holds_the_name_the_root_and_the_body_length() {
    let got = entry("rust", &[7; 32], 0x0102_0304_0506_0708);
    assert_eq!(got.len(), ENTRY_LEN);
    assert_eq!(&got[..4], b"rust");
    assert!(got[4..32].iter().all(|&b| b == 0));
    assert_eq!(got[32..64], [7; 32]);
    assert_eq!(got[64..], [8, 7, 6, 5, 4, 3, 2, 1]);
}

#[test]
fn a_name_of_32_bytes_fills_its_field() {
    let name = "a".repeat(32);
    let got = entry(&name, &[0; 32], 0);
    assert_eq!(&got[..32], name.as_bytes());
    assert_eq!(got[32..64], [0; 32]);
}

#[test]
fn the_marked_vfs_reads_while_alive() {
    assert!(may_read(40, 40, true, false, false));
    assert!(!may_read(40, 40, false, false, false));
}

#[test]
fn another_process_reads_only_as_a_system_installer() {
    assert!(!may_read(41, 40, true, false, false));
    assert!(!may_read(41, 40, true, true, false), "system tier alone");
    assert!(!may_read(41, 40, true, false, true), "an installer outside the system tier");
    assert!(may_read(41, 40, true, true, true));
}

#[test]
fn no_pid_zero_reads_even_with_no_vfs_marked() {
    assert!(!may_read(0, 0, true, false, false));
    assert!(!may_read(0, 0, true, true, true));
}

#[test]
fn a_recycled_pid_drops_the_mark_and_others_keep_it() {
    assert_eq!(mark_after(40, 40), 0);
    assert_eq!(mark_after(40, 41), 40);
    assert_eq!(mark_after(0, 41), 0);
}
