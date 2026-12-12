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

//! The header of a block as the draw proof of NoxJury and NoxTpmChallenge:
//! for blocks anvil mined under Cancun, Prague and Osaka and two mainnet
//! blocks, the header written from the node answer hashes to the block
//! hash and carries the mix as field 13; an answer with a field not known
//! or a gap is refused. tests/fixtures/headers holds the answers, cut to
//! the header fields and the hash.

use nonos_eth_rpc::{header_rlp, hex_bytes, rlp_list, rlp_string, string_field};
use sha3::{Digest, Keccak256};

const FIXTURES: [(&str, &str); 5] = [
    ("anvil_cancun", include_str!("fixtures/headers/anvil_cancun.json")),
    ("anvil_prague", include_str!("fixtures/headers/anvil_prague.json")),
    ("anvil_osaka", include_str!("fixtures/headers/anvil_osaka.json")),
    ("mainnet_26578594", include_str!("fixtures/headers/mainnet_26578594.json")),
    ("mainnet_26578595", include_str!("fixtures/headers/mainnet_26578595.json")),
];

/// The payloads of the items of an RLP list, read independently.
fn items(rlp: &[u8]) -> Vec<Vec<u8>> {
    fn item(b: &[u8]) -> (usize, usize) {
        let long = |n: usize| (1 + n, b[1..=n].iter().fold(0, |a, x| a * 256 + *x as usize));
        match b[0] {
            0..=0x7f => (0, 1),
            p @ 0x80..=0xb7 => (1, (p - 0x80) as usize),
            p @ 0xb8..=0xbf => long((p - 0xb7) as usize),
            p @ 0xc0..=0xf7 => (1, (p - 0xc0) as usize),
            p => long((p - 0xf7) as usize),
        }
    }
    let (start, size) = item(rlp);
    assert_eq!(start + size, rlp.len(), "one whole list");
    let (mut at, mut out) = (start, Vec::new());
    while at < rlp.len() {
        let (s, n) = item(&rlp[at..]);
        out.push(rlp[at + s..at + s + n].to_vec());
        at += s + n;
    }
    out
}

#[test]
fn each_header_hashes_to_its_block_and_holds_the_mix_at_13() {
    for (name, json) in FIXTURES {
        let obj = json.as_bytes();
        let h = header_rlp(obj).unwrap_or_else(|| panic!("{name}"));
        let hash = hex_bytes(string_field(obj, b"hash").unwrap()).unwrap();
        assert_eq!(Keccak256::digest(&h).to_vec(), hash, "{name}");
        let mix = hex_bytes(string_field(obj, b"mixHash").unwrap()).unwrap();
        let f = items(&h);
        assert!(f.len() >= 20, "{name}");
        assert_eq!(f[13], mix, "{name}");
        assert!(f[7].is_empty(), "{name}: difficulty zero after the merge");
    }
}

#[test]
fn a_field_not_known_or_a_gap_is_refused() {
    let json = FIXTURES[2].1;
    let unknown = json.replacen('{', "{\"futureRoot\":\"0x00\",", 1);
    assert_eq!(header_rlp(unknown.as_bytes()), None);
    let gap = json.replacen("\"baseFeePerGas\"", "\"notTheBaseFee\"", 1);
    assert_eq!(header_rlp(gap.as_bytes()), None);
    let not_hex = json.replacen("\"gasUsed\":\"0x", "\"gasUsed\":\"0xg", 1);
    assert_eq!(header_rlp(not_hex.as_bytes()), None);
    // Known fields left out at the end make a shorter header that no
    // longer hashes to the block: the caller refuses it on the hash.
    let mut short = String::from(json);
    for f in ["requestsHash", "parentBeaconBlockRoot"] {
        let at = short.find(&format!(",\"{f}\"")).unwrap();
        let end = at + 1 + short[at + 1..].find([',', '}']).unwrap();
        short.replace_range(at..end, "");
    }
    let h = header_rlp(short.as_bytes()).unwrap();
    assert_eq!(items(&h).len(), 19);
}

#[test]
fn the_rlp_is_that_of_the_specification() {
    assert_eq!(rlp_string(b"dog"), [0x83, b'd', b'o', b'g']);
    assert_eq!(rlp_string(b""), [0x80]);
    assert_eq!(rlp_string(&[0x0f]), [0x0f]);
    assert_eq!(rlp_string(&[0x04, 0x00]), [0x82, 0x04, 0x00]);
    assert_eq!(rlp_list(&[]), [0xc0]);
    let cat_dog = rlp_list(&[rlp_string(b"cat"), rlp_string(b"dog")]);
    assert_eq!(cat_dog, [0xc8, 0x83, b'c', b'a', b't', 0x83, b'd', b'o', b'g']);
    let long = [b'a'; 56];
    assert_eq!(rlp_string(&long)[..2], [0xb8, 56]);
    assert_eq!(rlp_string(&[7; 1024])[..3], [0xb9, 0x04, 0x00]);
}
