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

//! The receipt handed to nonos.prove.fetch, which carries it over Nym or
//! Tor only once the kernel hands it the approval of the person for its digest.
//! RECEIPT chunks in order, then STATUS by the digest until it is carried
//! or refused. The pure words' copies of the numbers of the wire are held to the
//! wire here, so a change there fails this build.

use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

use nonos_libc::{mk_idle_ms, mk_ipc_call_timeout, Deadline};
use nonos_proof_abi::wire::fetch::{receipt_bodies, Stage, FETCH_MAGIC, RECEIPT, STATUS};
use nonos_proof_abi::wire::fetch::{NOT_APPROVED, NOT_RECEIPT, NO_RELAY, RELAY, ROUTE};
use nonos_proof_abi::wire::{reply_body, request, ReplyError, FRAME_MAX};

use crate::failed_send::SendFailed;
use crate::pure::sent as s;

const _: () = assert!(s::NO_RELAY == NO_RELAY && s::ROUTE == ROUTE && s::RELAY == RELAY);
const _: () = assert!(s::NOT_APPROVED == NOT_APPROVED && s::NOT_RECEIPT == NOT_RECEIPT);
const _: () = assert!(s::UPLOADING == Stage::Uploading as u8 && s::HELD == Stage::Held as u8);
const _: () = assert!(s::FAILED == Stage::Failed as u8);

/// the service port of the nonos.prove.fetch (capsule_prove_fetch/src/serve.rs).
const PORT: u64 = 5202;
const CALL_MS: u64 = 10_000;
/// Longer than one carrying may take (capsule_prove_fetch desk/relay.rs).
const CARRY_MS: u64 = 240_000;
/// A reply that is not that of this call.
const EBADMSG: i32 = -74;

static ID: AtomicU32 = AtomicU32::new(1);

fn call(op: u16, body: &[u8]) -> Result<Vec<u8>, SendFailed> {
    let id = ID.fetch_add(1, Ordering::Relaxed);
    let tx = request(FETCH_MAGIC, op, id, body);
    let mut rx = vec![0u8; FRAME_MAX];
    let n = mk_ipc_call_timeout(PORT, tx.as_ptr(), tx.len(), rx.as_mut_ptr(), rx.len(), CALL_MS);
    let n =
        usize::try_from(n).map_err(|_| SendFailed::Call(i32::try_from(n).unwrap_or(EBADMSG)))?;
    match reply_body(rx.get(..n).unwrap_or(&[]), FETCH_MAGIC, op, id) {
        Ok(b) => Ok(b.to_vec()),
        Err(ReplyError::Status(st)) => Err(SendFailed::Carrier(st)),
        Err(_) => Err(SendFailed::Call(EBADMSG)),
    }
}

/// Hand the whole bundle over; the carrier must name it by `digest`.
pub fn hand(bundle: &[u8], digest: &[u8; 32]) -> Result<(), SendFailed> {
    let bodies = receipt_bodies(bundle);
    let Some((last, rest)) = bodies.split_last() else {
        return Err(SendFailed::Carrier(s::EINVAL));
    };
    for b in rest {
        call(RECEIPT, b)?;
    }
    match call(RECEIPT, last)? {
        named if named.as_slice() == digest.as_slice() => Ok(()),
        _ => Err(SendFailed::Digest),
    }
}

/// Wait for the carrying to end: Ok once carried, its refusal named else.
pub fn carried(digest: &[u8; 32]) -> Result<(), SendFailed> {
    let deadline = Deadline::after_ms(CARRY_MS);
    while !deadline.expired() {
        let reply = call(STATUS, digest)?;
        match reply.first().copied() {
            Some(s::HELD) => return Ok(()),
            Some(s::UPLOADING) => {
                mk_idle_ms(500);
            }
            _ => return Err(SendFailed::Call(EBADMSG)),
        }
    }
    Err(SendFailed::Wait)
}
