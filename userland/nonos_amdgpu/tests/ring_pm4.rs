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

//! The type-3 header over every opcode, body length and flag pair, held
//! to Linux PACKET3 and PACKET3_COMPUTE formulas.

use nonos_amdgpu::ring::{decode, encode, opcode, Header, Pm4Error, BODY_MAX};

/// nvd.h: PACKET3(op, n), n being the body length less one.
fn packet3(op: u32, n: u32) -> u32 {
    (3 << 30) | ((op & 0xFF) << 8) | ((n & 0x3FFF) << 16)
}

#[test]
fn every_header_round_trips_and_matches_packet3() {
    for op in 0..=255u8 {
        for body in 1..=BODY_MAX as u32 {
            for flags in 0..4u32 {
                let h = Header { opcode: op, body, compute: flags & 2 != 0, predicate: flags & 1 != 0 };
                let word = encode(h).expect("in range");
                assert_eq!(word, packet3(op as u32, body - 1) | flags);
                assert_eq!(decode(word), Ok(h));
            }
        }
    }
}

#[test]
fn a_body_out_of_range_is_refused() {
    let h = |body| Header { opcode: opcode::NOP, body, compute: false, predicate: false };
    assert_eq!(encode(h(0)), Err(Pm4Error::BodyEmpty));
    for body in [BODY_MAX as u32 + 1, 0x8000, u32::MAX] {
        assert_eq!(encode(h(body)), Err(Pm4Error::BodyTooLong { len: body as usize }));
    }
}

#[test]
fn every_type_and_reserved_pattern_decodes_as_its_rule_says() {
    for high in 0..4u32 {
        for low in 0..=255u32 {
            for middle in [0u32, 0x1234, 0x3FFF_FF, 0x2A_A5] {
                let word = high << 30 | (middle & 0x3F_FFFF) << 8 | low;
                let got = decode(word);
                match (high, (low >> 2) & 0x3F) {
                    (3, 0) => assert!(got.is_ok(), "{word:#010x}"),
                    (3, bits) => assert_eq!(got, Err(Pm4Error::Reserved { bits: bits as u8 })),
                    (t, _) => assert_eq!(got, Err(Pm4Error::NotType3 { packet_type: t as u8 })),
                }
            }
        }
    }
}

#[test]
fn the_type2_filler_is_not_a_type3_header() {
    assert_eq!(decode(0x8000_0000), Err(Pm4Error::NotType3 { packet_type: 2 }));
}

#[test]
fn compute_flag_matches_packet3_compute() {
    let h = Header { opcode: opcode::SET_SH_REG, body: 3, compute: true, predicate: false };
    assert_eq!(encode(h), Ok(packet3(0x76, 2) | 1 << 1));
}
