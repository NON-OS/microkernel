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

//! The TLV walk of a gen3 image built by hand: records after the 88-byte
//! header, each padded to four octets; a record that runs past the end
//! stops the walk, and a runtime section too short for its load offset
//! is passed over.

use crate::gen3::image::{find_iml, sections};

const SEC_RT: u32 = 19;
const IML: u32 = 52;

fn image(records: &[(u32, &[u8])]) -> Vec<u8> {
    let mut b = vec![0u8; 88];
    for (ty, data) in records {
        b.extend_from_slice(&ty.to_le_bytes());
        b.extend_from_slice(&(data.len() as u32).to_le_bytes());
        b.extend_from_slice(data);
        b.resize(b.len().next_multiple_of(4), 0);
    }
    b
}

#[test]
fn records_are_padded_to_four_octets() {
    let b = image(&[(7, &[1]), (SEC_RT, &[0, 0, 0x44, 0, 9, 9]), (IML, &[5; 3])]);
    let secs: Vec<_> = sections(&b).map(|s| (s.load_offset, s.data.to_vec())).collect();
    assert_eq!(secs, [(0x0044_0000, vec![9, 9])]);
    assert_eq!(find_iml(&b), Some(&[5u8; 3][..]));
}

#[test]
fn a_record_past_the_end_stops_the_walk_and_a_short_section_is_skipped() {
    let b = image(&[(SEC_RT, &[1, 2, 3]), (SEC_RT, &[0; 8])]);
    assert_eq!(sections(&b).count(), 1, "three octets hold no load offset");
    let mut cut = image(&[(SEC_RT, &[0; 8])]);
    cut.truncate(cut.len() - 2);
    assert_eq!(sections(&cut).count(), 0, "a record two octets short of its length");
    assert!(find_iml(&cut).is_none());
}
