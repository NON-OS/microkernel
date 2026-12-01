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
//! The WATCH, UNWATCH and ARM bodies are read strictly: every field where
//! the layout puts it, short refused, a pad byte that is not zero refused.

use super::body::{arm, unwatch_tcp, unwatch_udp, watch_tcp, watch_udp};

fn tcp(handle: u32, interest: u8, pad: [u8; 3], token: u64) -> Vec<u8> {
    let mut b = handle.to_le_bytes().to_vec();
    b.push(interest);
    b.extend_from_slice(&pad);
    b.extend_from_slice(&token.to_le_bytes());
    b
}

#[test]
fn a_tcp_watch_reads_each_field_where_the_layout_puts_it() {
    let b = tcp(0x0403_0201, 3, [0; 3], 0x1122_3344_5566_7788);
    assert_eq!(watch_tcp(&b), Some((0x0403_0201, 3, 0x1122_3344_5566_7788)));
    // Trailing bytes are a later field, not an error.
    let mut longer = b.clone();
    longer.push(9);
    assert_eq!(watch_tcp(&longer), watch_tcp(&b));
}

#[test]
fn a_tcp_watch_short_or_with_a_pad_set_is_refused() {
    let b = tcp(1, 1, [0; 3], 7);
    for n in 0..16 {
        assert_eq!(watch_tcp(&b[..n]), None, "{n} bytes");
    }
    for i in 0..3 {
        let mut pad = [0u8; 3];
        pad[i] = 1;
        assert_eq!(watch_tcp(&tcp(1, 1, pad, 7)), None, "pad byte {i}");
    }
}

#[test]
fn a_udp_watch_reads_port_interest_and_token_and_refuses_a_pad() {
    let mut b = 5353u16.to_le_bytes().to_vec();
    b.push(1);
    b.push(0);
    b.extend_from_slice(&42u64.to_le_bytes());
    assert_eq!(watch_udp(&b), Some((5353, 1, 42)));
    assert_eq!(watch_udp(&b[..11]), None);
    b[3] = 1;
    assert_eq!(watch_udp(&b), None);
}

#[test]
fn unwatch_and_arm_read_their_one_field_and_refuse_short() {
    assert_eq!(unwatch_tcp(&7u32.to_le_bytes()), Some(7));
    assert_eq!(unwatch_tcp(&[1, 2, 3]), None);
    assert_eq!(unwatch_udp(&53u16.to_le_bytes()), Some(53));
    assert_eq!(unwatch_udp(&[1]), None);
    assert_eq!(arm(&u64::MAX.to_le_bytes()), Some(u64::MAX));
    assert_eq!(arm(&[0; 7]), None);
}
