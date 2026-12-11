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
//! The one call of the market to the meter: OWNED, for the listing the work
//! cache asks about next. A blocking call with a short timeout, made after
//! a request is answered, never while one waits: the calls of the meter to
//! the market time out instead of waiting on this one.

use alloc::vec;

use nonos_libc::{mk_ipc_call_timeout, mk_service_lookup, mk_time_millis};
use nonos_payment_proto::{reply_body, request, OwnedAsk, OwnedReply, ReplyError};
use nonos_payment_proto::{ENOENT, HDR_LEN, OP_OWNED, OWNED_REPLY_LEN, SERVICE, STATUS_LEN};

use super::cache::{WorkCache, WorkKey};

const TIMEOUT_MS: u64 = 300;

/// The answer of the meter: Some(None) when it bought nothing for the listing,
/// None when it did not answer.
fn owned(key: WorkKey) -> Option<Option<OwnedReply>> {
    let (mut port, mut pid) = (0u32, 0u32);
    if mk_service_lookup(SERVICE.as_ptr(), SERVICE.len(), &mut port, &mut pid) != 0 || pid == 0 {
        return None;
    }
    // Any id but those of the last call: the reply is believed only for its own.
    let id = u32::try_from(mk_time_millis().rem_euclid(1 << 32)).unwrap_or(1);
    let tx = request(OP_OWNED, id, &OwnedAsk { chain_id: key.0, listing_id: key.1 }.encode())?;
    let mut rx = vec![0u8; HDR_LEN + STATUS_LEN + OWNED_REPLY_LEN];
    let (out, cap) = (rx.as_mut_ptr(), rx.len());
    let n = mk_ipc_call_timeout(port as u64, tx.as_ptr(), tx.len(), out, cap, TIMEOUT_MS);
    let got = rx.get(..usize::try_from(n).ok()?)?;
    match reply_body(got, OP_OWNED, id) {
        Ok(b) => OwnedReply::parse(b).map(Some),
        Err(ReplyError::Status(ENOENT)) => Some(None),
        Err(_) => None,
    }
}

/// Ask the meter about one listing the cache wants, keeping its answer.
pub fn ask_owned(cache: &mut WorkCache, now: u64) {
    if let Some(key) = cache.next_owned() {
        if let Some(reply) = owned(key) {
            cache.put_owned(key, reply, now);
        }
    }
}
