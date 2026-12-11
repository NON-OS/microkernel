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

//! The wire form of a doorbell: it round trips, and a short, wrong or overfull
//! doorbell or an entry with undefined bits is refused.

use crate::watch::doorbell::{self, HEADER, MAX_ENTRIES};
use crate::watch::doorbell_read::{decode_header, entry, Bad};
use crate::watch::table::{Ready, READ};

#[test]
fn a_doorbell_round_trips_through_its_wire_form() {
    let entries: Vec<Ready> = (0..MAX_ENTRIES as u64)
        .map(|t| Ready { token: t.wrapping_mul(0x9E37_79B9_7F4A_7C15), bits: (t % 15 + 1) as u8 })
        .collect();
    let mut buf = vec![0u8; HEADER + 12 * MAX_ENTRIES];
    let n = doorbell::encode(4460, 77, true, &entries, &mut buf).unwrap();
    assert_eq!(n, buf.len());
    let h = decode_header(&buf).unwrap();
    assert_eq!((h.port, h.seq, h.count, h.more), (4460, 77, MAX_ENTRIES as u16, true));
    for (i, e) in entries.iter().enumerate() {
        assert_eq!(entry(&buf, &h, i as u16), Some(*e));
    }
    assert_eq!(entry(&buf, &h, h.count), None);
}

#[test]
fn a_doorbell_that_is_short_or_wrong_is_refused() {
    let mut buf = vec![0u8; HEADER + 12];
    let n = doorbell::encode(1, 1, false, &[Ready { token: 9, bits: READ }], &mut buf).unwrap();
    assert_eq!(decode_header(&buf[..HEADER - 1]), Err(Bad::Short));
    assert_eq!(decode_header(&buf[..n - 1]), Err(Bad::Truncated));
    let mut bad = buf.clone();
    bad[0] ^= 1;
    assert_eq!(decode_header(&bad), Err(Bad::Magic));
    let mut bad = buf.clone();
    bad[4] = 2;
    assert_eq!(decode_header(&bad), Err(Bad::Version));
    let mut bad = buf.clone();
    bad[20] = 2;
    assert_eq!(decode_header(&bad), Err(Bad::Flags));
    let mut bad = buf.clone();
    bad[18..20].copy_from_slice(&(MAX_ENTRIES as u16 + 1).to_le_bytes());
    assert_eq!(decode_header(&bad), Err(Bad::TooMany));
    // Too many entries to write, or no room: refused, nothing half written.
    let many = vec![Ready { token: 0, bits: READ }; MAX_ENTRIES + 1];
    assert_eq!(doorbell::encode(1, 1, false, &many, &mut vec![0; 8192]), None);
    assert_eq!(doorbell::encode(1, 1, false, &many[..1], &mut [0u8; HEADER]), None);
}

#[test]
fn an_entry_with_undefined_or_no_bits_is_refused() {
    let mut buf = vec![0u8; HEADER + 12];
    doorbell::encode(1, 1, false, &[Ready { token: 9, bits: READ }], &mut buf).unwrap();
    let h = decode_header(&buf).unwrap();
    buf[HEADER + 8] = 0x10;
    assert_eq!(entry(&buf, &h, 0), None);
    buf[HEADER + 8] = 0;
    assert_eq!(entry(&buf, &h, 0), None);
    buf[HEADER + 8] = READ;
    buf[HEADER + 9] = 1;
    assert_eq!(entry(&buf, &h, 0), None, "bits above the low byte");
}
