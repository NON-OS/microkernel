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
//! DEV_QUOTE (64) and DEV_QUOTED (65), ADR 0003. 64: the kernel quotes the
//! receipt of the build for the developer key of the app (operation 16),
//! the document fills link 7, and the keyring keeps the quoted receipt and
//! answers with its BLAKE3, never with the document. 65: the quoted receipt
//! of the asker, once the person approved its publish on the strip, once;
//! EACCES at every other time.

use alloc::format;
use alloc::vec::Vec;

use nonos_devkey::quote_wire::Quote;
use nonos_ed25519::KeyPair;
use nonos_libc::mk_time_millis;

use super::handle_publish::Who;
use super::quote_call::{quote_publish, PUBLISH_DOC_MAX};
use super::table;
use crate::protocol::{encode_response, EACCES, EBUSY, EINVAL};

fn say(w: &Who<'_>, said: &str) {
    let text = super::audit::line(&w.id, None, w.name, w.pid, said);
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(text.as_bytes());
}

fn now() -> u64 {
    mk_time_millis().max(0) as u64
}

/// The receipt of `q` with the publish document of this machine as link 7.
fn quoted(key: &KeyPair, q: &Quote<'_>) -> Result<Vec<u8>, i32> {
    let mut doc = [0u8; PUBLISH_DOC_MAX];
    let n =
        quote_publish(&key.public, q.caps, q.receipt, q.trailer, &mut doc).map_err(|e| e as i32)?;
    let doc = doc.get(..n).ok_or(EINVAL)?;
    nonos_receipt::quoted(q.receipt, doc).map_err(|_| EINVAL)
}

pub fn quote(seq: u32, key: &KeyPair, w: &Who<'_>, q: &Quote<'_>) -> Vec<u8> {
    let receipt = match quoted(key, q) {
        Ok(r) => r,
        Err(e) => {
            say(w, &format!("receipt not quoted: {e}"));
            return encode_response(seq, e, &[]);
        }
    };
    let hash = *blake3::hash(&receipt).as_bytes();
    if !table::kept(|k| k.put(w.pid, hash, receipt, now())) {
        return encode_response(seq, EBUSY, &[]);
    }
    say(w, "receipt quoted and kept");
    encode_response(seq, 0, &hash)
}

pub fn taken(seq: u32, pid: u32) -> Vec<u8> {
    match table::kept(|k| k.take(pid, now())) {
        Some(receipt) => {
            let mut body = (receipt.len() as u32).to_le_bytes().to_vec();
            body.extend_from_slice(&receipt);
            encode_response(seq, 0, &body)
        }
        None => encode_response(seq, EACCES, &[]),
    }
}
