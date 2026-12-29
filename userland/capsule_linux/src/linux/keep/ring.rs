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

//! The run role's client of the keyring's two home operations
//! (nonos_lock::home_wire): a listing's key, new or kept. The answer's
//! bytes are wiped once the key is taken from them.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{ipc_call, slice::service::service_lookup_into};
use nonos_lock::home_wire::{new_request, open_request, E_LOCKED, E_NOKEEP, KEY_LEN};
use nonos_lock::wipe::secure_zero;
use nonos_lock::wire::{reply, Secret, E_BUSY, E_WRONG, OK, REPLY_HDR_LEN};

use super::key::{Ring, Unkeyed};
use super::wire::KEY_MAX;

const SERVICE: &[u8] = b"keyring";
/// A home op opens one sealed key: well under a second.
const CALL_MS: u64 = 5_000;
const REPLY_MAX: usize = REPLY_HDR_LEN + KEY_LEN + KEY_MAX as usize;

/// The keyring, asked for the home of `listing`.
pub struct KeyRing<'a> {
    pub listing: &'a [u8],
    pub seq: u32,
}

fn why(status: i32) -> Unkeyed {
    match status {
        E_LOCKED => Unkeyed::Locked,
        E_NOKEEP => Unkeyed::NoKeep,
        E_WRONG => Unkeyed::Wrong,
        _ => Unkeyed::Busy,
    }
}

impl KeyRing<'_> {
    /// The answer to `request` once its key is taken out, or why there is
    /// none.
    fn call(&mut self, request: Option<Secret>) -> Result<Vec<u8>, Unkeyed> {
        let request = request.ok_or(Unkeyed::Wrong)?;
        let (mut port, mut pid) = (0u32, 0u32);
        if service_lookup_into(SERVICE, Some(&mut port), Some(&mut pid)) < 0 || port == 0 {
            return Err(Unkeyed::Busy);
        }
        let mut rx = vec![0u8; REPLY_MAX];
        let n = ipc_call(port as u64, request.as_slice(), &mut rx[..], CALL_MS);
        let got = usize::try_from(n).ok().filter(|&n| n >= REPLY_HDR_LEN);
        let out = match got.and_then(|n| reply(&rx[..n.min(rx.len())], self.seq)) {
            Some((OK, body)) if body.len() >= KEY_LEN => Ok(body.to_vec()),
            Some((E_BUSY, _)) | None => Err(Unkeyed::Busy),
            Some((status, _)) => Err(why(status)),
        };
        secure_zero(&mut rx);
        self.seq = self.seq.wrapping_add(1);
        out
    }
}

fn key_of(body: &mut [u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    key.copy_from_slice(&body[..KEY_LEN]);
    secure_zero(body);
    key
}

impl Ring for KeyRing<'_> {
    fn new_key(&mut self) -> Result<([u8; 32], Vec<u8>), Unkeyed> {
        let mut body = self.call(new_request(self.seq, self.listing))?;
        let sealed = body[KEY_LEN..].to_vec();
        if sealed.is_empty() {
            secure_zero(&mut body);
            return Err(Unkeyed::Busy);
        }
        Ok((key_of(&mut body), sealed))
    }

    fn open_key(&mut self, sealed: &[u8]) -> Result<[u8; 32], Unkeyed> {
        let mut body = self.call(open_request(self.seq, self.listing, sealed))?;
        Ok(key_of(&mut body))
    }
}
