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

//! A Record to the bytes decode.rs reads, unsigned; the signatures are
//! made over message() and put after it by attach().

use alloc::vec::Vec;

use crate::layout::{DOMAIN, MAGIC, VERSION};
use crate::record::{Body, Record};

fn sized(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

/// The signed part of the record: the head and the body.
pub fn unsigned(r: &Record) -> Vec<u8> {
    let mut body = Vec::new();
    match &r.body {
        Body::Hello { machine_id, nym } => {
            body.extend_from_slice(machine_id);
            body.extend_from_slice(nym);
        }
        Body::Listing { machine_id, app_id, listing_id, release, receipt, shape } => {
            body.extend_from_slice(machine_id);
            body.extend_from_slice(listing_id);
            sized(&mut body, app_id.as_bytes());
            sized(&mut body, release);
            sized(&mut body, receipt);
            sized(&mut body, shape);
        }
        Body::Tombstone { app_id, listing_id } => {
            body.extend_from_slice(listing_id);
            sized(&mut body, app_id.as_bytes());
        }
    }
    let mut out = Vec::with_capacity(crate::layout::HEAD + body.len());
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&[r.kind() as u8, VERSION, 0, 0]);
    out.extend_from_slice(&r.publisher.ed25519);
    out.extend_from_slice(&r.publisher.mldsa65);
    out.extend_from_slice(&r.seq.to_le_bytes());
    out.extend_from_slice(&r.expiry_ms.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

/// What both signatures sign: DOMAIN, then the signed part.
pub fn message(signed_part: &[u8]) -> Vec<u8> {
    let mut m = Vec::with_capacity(DOMAIN.len() + signed_part.len());
    m.extend_from_slice(DOMAIN);
    m.extend_from_slice(signed_part);
    m
}

/// The whole record: the signed part, then the two signatures.
pub fn attach(mut signed_part: Vec<u8>, ed25519: &[u8; 64], mldsa65: &[u8; nonos_mldsa65::SIG_LEN]) -> Vec<u8> {
    signed_part.extend_from_slice(ed25519);
    signed_part.extend_from_slice(mldsa65);
    signed_part
}
