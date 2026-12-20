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

//! GetInfo goes out once on the key's channel; the answer is taken through
//! keep-alives, and the wait stops at an error frame or when time is spent.

use nonos_usbnet::mock::{Call, MockBus};

use crate::ctaphid::{get_info, CMD_CBOR, GET_INFO};
use crate::getinfo_tests::answer;
use crate::keyside::first;

fn bus() -> MockBus {
    MockBus::new(Box::new(|_| Ok(vec![])))
}

#[test]
fn get_info_asks_once_and_waits_through_keep_alives() {
    let (mut b, cid) = (bus(), [1, 2, 3, 4]);
    let a = answer(&["FIDO_2_1"]);
    let reports = [first(cid, 0xBB, 1, &[1]), first(cid, CMD_CBOR, a.len() as u16, &a)];
    b.0.borrow_mut().notices.extend(reports);
    assert_eq!(get_info(&mut b, (3, 2), cid, || true), Ok(a));
    let sent: Vec<_> =
        b.0.borrow()
            .calls
            .iter()
            .filter_map(|c| match c {
                Call::InterruptOut(2, p) => Some(p.clone()),
                _ => None,
            })
            .collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0][..8], [1, 2, 3, 4, CMD_CBOR, 0, 1, GET_INFO]);
}

#[test]
fn get_info_stops_at_an_error_frame_or_the_end_of_time() {
    let (mut b, cid) = (bus(), [1, 2, 3, 4]);
    b.0.borrow_mut().notices.push_back(first(cid, 0xBF, 1, &[0x7F]));
    assert_eq!(get_info(&mut b, (3, 2), cid, || true), Err(-5));
    let mut left = 50;
    let wait = move || {
        left -= 1;
        left > 0
    };
    assert_eq!(get_info(&mut bus(), (3, 2), cid, wait), Err(-110));
}
