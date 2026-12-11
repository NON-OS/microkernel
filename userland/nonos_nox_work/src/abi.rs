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

//! ABI encoding for the calls here: static words inline in the head, and
//! dynamic bytes or bytes32[] behind an offset, each tail length-prefixed
//! and padded to a whole word.

use alloc::vec::Vec;

/// One head argument of a call.
pub enum Arg<'a> {
    Word([u8; 32]),
    Bytes(&'a [u8]),
    Words(&'a [[u8; 32]]),
    /// A fixed-size bytes[N]: dynamic, so an offset in the head, then N
    /// offsets from the start of its own block, then each bytes' tail.
    BytesN(&'a [&'a [u8]]),
}

pub fn encode(selector: [u8; 4], args: &[Arg]) -> Vec<u8> {
    let head = 32 * args.len();
    let mut out = Vec::from(selector);
    let mut tail = Vec::new();
    for a in args {
        match a {
            Arg::Word(w) => out.extend_from_slice(w),
            Arg::Bytes(b) => {
                out.extend_from_slice(&uint(head + tail.len()));
                tail.extend_from_slice(&uint(b.len()));
                tail.extend_from_slice(b);
                tail.resize(tail.len().next_multiple_of(32), 0);
            }
            Arg::Words(ws) => {
                out.extend_from_slice(&uint(head + tail.len()));
                tail.extend_from_slice(&uint(ws.len()));
                ws.iter().for_each(|w| tail.extend_from_slice(w));
            }
            Arg::BytesN(bs) => {
                out.extend_from_slice(&uint(head + tail.len()));
                tail.extend_from_slice(&bytes_n(bs));
            }
        }
    }
    out.extend_from_slice(&tail);
    out
}

/// The block of a bytes[N]: N offsets, then each length and padded bytes.
pub fn bytes_n(bs: &[&[u8]]) -> Vec<u8> {
    let mut heads = Vec::new();
    let mut tails = Vec::new();
    for b in bs {
        heads.extend_from_slice(&uint(32 * bs.len() + tails.len()));
        tails.extend_from_slice(&uint(b.len()));
        tails.extend_from_slice(b);
        tails.resize(tails.len().next_multiple_of(32), 0);
    }
    heads.extend_from_slice(&tails);
    heads
}

pub fn uint(n: usize) -> [u8; 32] {
    word(&(n as u128).to_be_bytes())
}

pub fn u128_word(n: u128) -> [u8; 32] {
    word(&n.to_be_bytes())
}

pub fn u64_word(n: u64) -> [u8; 32] {
    word(&n.to_be_bytes())
}

pub fn addr_word(a: &[u8; 20]) -> [u8; 32] {
    word(a)
}

/// `bytes` right-aligned in a zero word, as abi.encode puts any value
/// narrower than 32 bytes.
pub fn word(bytes: &[u8]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[32 - bytes.len()..].copy_from_slice(bytes);
    w
}
