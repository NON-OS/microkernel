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

//! Any bytes as what the Realtek card reader writes back for a command and
//! as the READ or WRITE body a client sends, read by the driver as it ships
//! (`wire/response.rs`, `protocol/rw.rs`): a response is taken only whole,
//! with its start bits clear and, when the command checks it, its CRC7 good,
//! and its words are the bytes the chip wrote; a range is taken only for a
//! body of exactly its length, one to the most blocks, inside the card and
//! nameable by a 32-bit argument.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rtsx_proofs::protocol::{parse_rw, BLOCK_BYTES, MAX_RW_BLOCKS, RW_HEADER_LEN};
use rtsx_proofs::regs::sd::{SD_CRC7_ERR, SD_NO_CHECK_CRC7, SD_RSP_TYPE_R0, SD_RSP_TYPE_R2};
use rtsx_proofs::wire::parse;

fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

fn response(rsp_type: u8, results: &[u8]) {
    let Ok(r) = parse(results, rsp_type) else { return };
    if rsp_type == SD_RSP_TYPE_R0 {
        return assert_eq!(r.words, [0; 4], "an R0 response holds nothing");
    }
    let r2 = rsp_type == SD_RSP_TYPE_R2;
    let stat = if r2 { 16 } else { 5 };
    assert!(results.len() > stat + 1, "a short response taken");
    let p = &results[1..];
    assert_eq!(p[0] & 0xC0, 0, "start bits set");
    assert!(rsp_type & SD_NO_CHECK_CRC7 != 0 || p[stat] & SD_CRC7_ERR == 0, "a CRC7 error taken");
    if r2 {
        let mut b = p[..16].to_vec();
        b.push(1);
        assert!((0..4).all(|i| r.words[i] == be32(&b[1 + i * 4..])), "R2 words");
    } else {
        assert_eq!(r.words, [be32(&p[1..]), 0, 0, 0], "a short response's word");
    }
}

fn range(body: &[u8], blocks: u64, write: bool) {
    let Ok(s) = parse_rw(body, blocks, write) else { return };
    let lba = u64::from_le_bytes(body[..8].try_into().unwrap());
    let count = u32::from_le_bytes(body[8..12].try_into().unwrap());
    assert!(count >= 1 && count <= MAX_RW_BLOCKS && u32::from(s.count) == count);
    assert_eq!(u64::from(s.lba), lba, "the range moved");
    assert!(lba + u64::from(count) <= blocks, "a range past the card");
    let data = if write { count as usize * BLOCK_BYTES } else { 0 };
    assert_eq!(body.len(), RW_HEADER_LEN + data, "a body of another length");
}

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_first_chunk::<9>() else { return };
    response(head[0], rest);
    let blocks = u64::from_le_bytes(head[1..].try_into().unwrap()) >> (head[0] & 31);
    range(rest, blocks, head[0] & 0x40 != 0);
});
