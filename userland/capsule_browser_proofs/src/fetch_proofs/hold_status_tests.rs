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

//! A proxy's status answer is read only when it is one, in format 1 or in
//! net.anon's format 2 with its availability checked.

use crate::browser::net::mixnet::status::{read, Progress, STATUS_ASK};

#[test]
fn a_status_answer_is_read_only_when_it_is_one() {
    assert_eq!(STATUS_ASK, 6);
    assert_eq!(
        read(&[3, 1, 0, 5, 5]),
        Some(Progress { ready: false, step: 5, steps: 5, silent: None, unavailable: None })
    );
    assert_eq!(
        read(&[3, 1, 1, 2, 2]),
        Some(Progress { ready: true, step: 2, steps: 2, silent: None, unavailable: None })
    );
    assert_eq!(read(&[0]), None, "an older net.socks5 answers the ask as a reset");
    assert_eq!(read(&[1]), None, "an older net.anon closes it");
    assert_eq!(read(&[3, 2, 0, 1, 1]), None, "another format");
    assert_eq!(read(&[3, 1, 0, 6, 5]), None, "a step past the last");
    assert_eq!(read(&[3, 1, 0, 0, 5]), None, "no step 0");
    assert_eq!(read(&[3, 1, 2, 1, 5]), None);
    assert_eq!(read(&[3, 1, 0, 1, 5, 0, 0]), None, "too long");
}

/* net.anon's format 2: format 1, then whether Tor is available and why not. */
#[test]
fn format_two_carries_availability_and_is_checked() {
    let up = read(&[3, 2, 1, 5, 5, 1, 0]).expect("up");
    assert_eq!(up, Progress { ready: true, step: 5, steps: 5, silent: None, unavailable: None });
    let gone = read(&[3, 2, 0, 4, 5, 2, 5]).expect("unavailable");
    assert_eq!(gone.unavailable, Some(5));
    assert_eq!(read(&[3, 2, 0, 4, 5, 2, 0]), None, "unavailable with no reason");
    assert_eq!(read(&[3, 2, 0, 4, 5, 0, 3]), None, "a reason while starting");
    assert_eq!(read(&[3, 2, 0, 4, 5, 9, 1]), None, "no such availability");
}
