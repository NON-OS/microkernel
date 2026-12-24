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
//! A JPEG is decoded from at most a thousand scans. Each scan walks every
//! block of its components, so a file of thousands of scans that carry no
//! data cost that many walks of the picture; past the thousandth the file
//! is refused, and a picture of fewer scans still decodes.

use nonos_toolkit::image::jpeg::coef::decode_scaled;

fn segment(out: &mut Vec<u8>, marker: u8, body: &[u8]) {
    out.extend_from_slice(&[0xFF, marker]);
    out.extend_from_slice(&((body.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(body);
}

/// An 8 by 8 grey baseline JPEG of `scans` scans of its one component.
/// Its DC and AC tables each hold one code of one bit, symbol 0, so the
/// zero bits each scan ends on decode as a block of no change: every scan
/// is a whole walk of the picture from no data.
fn scans(scans: usize) -> Vec<u8> {
    let mut j = vec![0xFF, 0xD8];
    let mut dqt = vec![0];
    dqt.extend_from_slice(&[1; 64]);
    segment(&mut j, 0xDB, &dqt);
    segment(&mut j, 0xC0, &[8, 0, 8, 0, 8, 1, 1, 0x11, 0]);
    let mut one = vec![0; 16];
    one[0] = 1;
    one.push(0);
    let mut dht = vec![0x00];
    dht.extend_from_slice(&one);
    dht.push(0x10);
    dht.extend_from_slice(&one);
    segment(&mut j, 0xC4, &dht);
    for _ in 0..scans {
        segment(&mut j, 0xDA, &[1, 1, 0x00, 0, 63, 0]);
        j.push(0x00);
    }
    j.extend_from_slice(&[0xFF, 0xD9]);
    j
}

fn decode(file: &[u8]) -> bool {
    decode_scaled(file, 0, 1 << 20, &mut |_, _| {}).is_ok()
}

#[test]
fn a_thousand_scans_still_decode() {
    assert!(decode(&scans(1)));
    assert!(decode(&scans(1000)));
}

#[test]
fn a_file_of_more_than_a_thousand_scans_is_refused() {
    assert!(!decode(&scans(1001)));
    assert!(!decode(&scans(20_000)));
}
