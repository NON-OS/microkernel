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
//! Naming the machine's audio when it cannot play.
//! A peer that sleeps, and a link that checks its packets (Vol 4, Part D):
//! with data waiting, a sleeping peer is woken, once each RESEND_MS and no
//! more, and never when nothing waits; nothing is queued before the link
//! is Active; and once both sides agree to it every packet carries the CRC.

use super::h5_link_tests::{active_with_window_one, SYNC_RESPONSE};
use nonos_bt_hci::uart::h5::H5;

// Link control, unreliable, ack 0, length 2: SLEEP and WAKEUP.
const SLEEP: [u8; 8] = [0xc0, 0x00, 0x2f, 0x00, 0xd0, 0x07, 0x78, 0xc0];
const WAKEUP: [u8; 8] = [0xc0, 0x00, 0x2f, 0x00, 0xd0, 0x05, 0xfa, 0xc0];
// A CONFIG RESPONSE of window 1 with the CRC; its checksum 0xc0 sent escaped.
const CONFIG_RESPONSE_CRC: [u8; 10] = [0xc0, 0x00, 0x3f, 0x00, 0xdb, 0xdc, 0x04, 0x7b, 0x11, 0xc0];
const RESEND_MS: u64 = 250;

#[test]
fn a_sleeping_peer_is_woken_for_waiting_data_once_each_resend() {
    let mut h5 = active_with_window_one();
    assert!(h5.send(1, &[0x03, 0x0c, 0x00]));
    assert!(h5.poll_out(3, 250).is_some(), "the command");
    h5.feed(&SLEEP, 4);
    assert_eq!(h5.poll_out(5, 250), Some(WAKEUP.to_vec()), "woken for the command");
    assert_eq!(h5.poll_out(5 + RESEND_MS - 1, 250), None, "not again so soon");
    assert_eq!(h5.poll_out(5 + RESEND_MS, 250), Some(WAKEUP.to_vec()), "and again after");
}

#[test]
fn a_sleeping_peer_with_nothing_waiting_is_left_asleep() {
    let mut h5 = active_with_window_one();
    h5.feed(&SLEEP, 3);
    assert_eq!(h5.poll_out(4, 250), None);
}

#[test]
fn nothing_is_queued_before_the_link_is_active() {
    let mut h5 = H5::default();
    assert!(!h5.send(1, &[0x03, 0x0c, 0x00]));
    h5.poll_out(0, 250);
    h5.feed(&SYNC_RESPONSE, 1);
    assert!(!h5.send(1, &[0x03, 0x0c, 0x00]), "Initialized is not Active");
}

#[test]
fn once_both_agree_to_it_a_packet_carries_the_crc() {
    let mut h5 = H5::default();
    h5.poll_out(0, 250);
    h5.feed(&SYNC_RESPONSE, 1);
    h5.poll_out(1, 250);
    h5.feed(&CONFIG_RESPONSE_CRC, 2);
    assert!(h5.active() && h5.send(1, &[0x03, 0x0c, 0x00]));
    let f = h5.poll_out(3, 250).expect("the command");
    // Reliable with the integrity check, seq 0, ack 0: header octet 0xc0,
    // sent escaped; the command, then its CRC.
    let header = [0xdb, 0xdc, 0x31, 0x00, 0x0e];
    assert_eq!(f[1..6], header, "the data integrity check bit");
    assert_eq!(f[6..9], [0x03, 0x0c, 0x00]);
    assert_eq!(f.len(), 12, "two CRC octets after the payload");
}
