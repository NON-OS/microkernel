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

//! eth_getProof at one block: the account of an address and some of its
//! storage slots, as proof nodes. Only the nodes and the slot keys are
//! read; the values a node writes beside them are not, since the proof is
//! what nonos_eth_proof checks against a root the reader trusts.

use alloc::vec::Vec;

use super::hex_text::hex_bytes;
use super::json_array::{array_field, array_strings};
use super::json_scan::{objects, string_field};

/// No proof of a 64-nibble key is longer, so no answer may be.
pub const PROOF_NODES_MAX: usize = 65;
/// A branch, the largest node, is 532 bytes.
pub const PROOF_NODE_BYTES_MAX: usize = 1024;

/// eth_getProof of `address` for `slots` at block `block`.
pub fn request_proof(address: &[u8; 20], slots: &[[u8; 32]], block: u64, id: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(slots.len().saturating_mul(70).saturating_add(160));
    out.extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"method\":\"eth_getProof\",\"params\":[\"");
    super::append::append_hex20(&mut out, address);
    out.extend_from_slice(b"\",[");
    for (i, slot) in slots.iter().enumerate() {
        if i > 0 {
            out.push(b',');
        }
        out.push(b'"');
        super::append::append_hex_bytes(&mut out, slot);
        out.push(b'"');
    }
    out.extend_from_slice(b"],\"");
    super::append::append_quantity(&mut out, block);
    out.extend_from_slice(b"\"],\"id\":");
    super::append::append_dec_u64(&mut out, id);
    out.extend_from_slice(b"}");
    out
}

/// The nodes of an account proof, and of each storage proof with its key.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Proofs {
    pub account: Vec<Vec<u8>>,
    pub storage: Vec<([u8; 32], Vec<Vec<u8>>)>,
}

/// The proofs of an eth_getProof result object; None if any part is not
/// whole: a node not hex, too long or too many, a key not 32 bytes.
pub fn parse_proof(result: &[u8], slots_most: usize) -> Option<Proofs> {
    let account = nodes(array_field(result, b"accountProof")?)?;
    let entries = objects(array_field(result, b"storageProof")?);
    if entries.len() > slots_most {
        return None;
    }
    let mut storage = Vec::with_capacity(entries.len());
    for entry in entries {
        let key = hex_bytes(string_field(entry, b"key")?)?;
        // A node may drop leading zeros of a key it echoes.
        let at = 32usize.checked_sub(key.len())?;
        let mut word = [0u8; 32];
        word.get_mut(at..)?.copy_from_slice(&key);
        storage.push((word, nodes(array_field(entry, b"proof")?)?));
    }
    Some(Proofs { account, storage })
}

fn nodes(body: &[u8]) -> Option<Vec<Vec<u8>>> {
    let texts = array_strings(body, PROOF_NODES_MAX)?;
    let mut out = Vec::with_capacity(texts.len());
    for t in texts {
        let node = hex_bytes(t)?;
        if node.is_empty() || node.len() > PROOF_NODE_BYTES_MAX {
            return None;
        }
        out.push(node);
    }
    Some(out)
}
