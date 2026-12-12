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

//! The RLP header of a block, from the object eth_getBlockByNumber answers,
//! as nox/vyper/tools/block_header.py writes it: the proof NoxJury.draw and
//! NoxTpmChallenge.audit read the RANDAO mix of a block from. A field this
//! list does not know refuses the object, so no header is sent short; the
//! caller checks that its keccak-256 is the hash of the block.

use alloc::vec::Vec;

use super::hex_text::hex_bytes;
use super::json_scan::string_field;
use super::rlp::{rlp_list, rlp_string};

/// The header fields in order, London to Osaka; true for a number.
const FIELDS: [(&[u8], bool); 21] = [
    (b"parentHash", false),
    (b"sha3Uncles", false),
    (b"miner", false),
    (b"stateRoot", false),
    (b"transactionsRoot", false),
    (b"receiptsRoot", false),
    (b"logsBloom", false),
    (b"difficulty", true),
    (b"number", true),
    (b"gasLimit", true),
    (b"gasUsed", true),
    (b"timestamp", true),
    (b"extraData", false),
    (b"mixHash", false),
    (b"nonce", false),
    (b"baseFeePerGas", true),
    (b"withdrawalsRoot", false),
    (b"blobGasUsed", true),
    (b"excessBlobGas", true),
    (b"parentBeaconBlockRoot", false),
    (b"requestsHash", false),
];
/// The fields of the answer that are not part of the header.
const NOT_HEADER: [&[u8]; 8] = [
    b"hash",
    b"size",
    b"totalDifficulty",
    b"transactions",
    b"uncles",
    b"withdrawals",
    b"sealFields",
    b"author",
];

/// The header of the block object `obj`; None for a field not known, a
/// field missing before a later one, or a value that is not hex.
pub fn header_rlp(obj: &[u8]) -> Option<Vec<u8>> {
    let known = |k: &[u8]| NOT_HEADER.contains(&k) || FIELDS.iter().any(|(f, _)| *f == k);
    if !keys(obj)?.into_iter().all(known) {
        return None;
    }
    let (mut items, mut ended) = (Vec::with_capacity(FIELDS.len()), false);
    for (name, number) in FIELDS {
        match string_field(obj, name) {
            None => ended = true,
            Some(_) if ended => return None,
            Some(v) if number => items.push(rlp_string(&number_bytes(v)?)),
            Some(v) => items.push(rlp_string(&hex_bytes(v)?)),
        }
    }
    Some(rlp_list(&items))
}

/// A quantity "0x..." of any size as big-endian bytes with no leading zero.
fn number_bytes(text: &[u8]) -> Option<Vec<u8>> {
    let digits = text.strip_prefix(b"0x")?;
    let nib = |c: &u8| (*c as char).to_digit(16).map(|v| v as u8);
    let mut out = Vec::with_capacity(digits.len() / 2 + 1);
    let (head, rest) = digits.split_at(digits.len() % 2);
    if let [one] = head {
        out.push(nib(one)?);
    }
    for p in rest.chunks(2) {
        out.push(nib(p.first()?)? << 4 | nib(p.get(1)?)?);
    }
    let first = out.iter().position(|b| *b != 0).unwrap_or(out.len());
    Some(out.split_off(first))
}

/// The keys of the top level of a JSON object.
fn keys(obj: &[u8]) -> Option<Vec<&[u8]>> {
    let (mut out, mut depth, mut i) = (Vec::new(), 0u32, 0usize);
    while let Some(&b) = obj.get(i) {
        match b {
            b'"' => {
                let start = i.checked_add(1)?;
                let end = start.checked_add(obj.get(start..)?.iter().position(|c| *c == b'"')?)?;
                let colon =
                    obj.get(end.checked_add(1)?..)?.iter().find(|c| !c.is_ascii_whitespace());
                if depth == 1 && colon == Some(&b':') {
                    out.push(obj.get(start..end)?);
                }
                i = end;
            }
            b'{' | b'[' => depth = depth.checked_add(1)?,
            b'}' | b']' => depth = depth.checked_sub(1)?,
            _ => {}
        }
        i = i.checked_add(1)?;
    }
    Some(out)
}
