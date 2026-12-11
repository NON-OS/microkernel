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
//! Opening what a packet carried to this client: the acknowledgement it
//! must send on, then the public half of the key agreement of the sender, then
//! the fragment sealed under what that agreement makes. The exact inverse
//! of `build_payload`: the same agreement, made from the other side.

use alloc::vec::Vec;

use super::shared::PACKET_KEY_BYTES;
use crate::crypto::aes::Ctr64Be;
use crate::crypto::hkdf_blake3::{expand, extract};
use crate::crypto::x25519_shared;
use crate::message::ACK_OVERHEAD;

pub struct Opened {
    /// The acknowledgement: the padded address of the first hop, then its packet.
    pub ack: Vec<u8>,
    pub fragment: Vec<u8>,
}

/// Opens `payload` with this client encryption `secret`, or None when it
/// is too short to hold the parts or the agreement cannot be made.
pub fn open_payload(payload: &[u8], secret: &[u8; 32]) -> Option<Opened> {
    if payload.len() <= ACK_OVERHEAD + 32 {
        return None;
    }
    let (ack, rest) = payload.split_at(ACK_OVERHEAD);
    let (ephemeral, sealed) = rest.split_at(32);
    let mut public = [0u8; 32];
    public.copy_from_slice(ephemeral);
    let mut shared = [0u8; 32];
    x25519_shared(secret, &public, &mut shared).ok()?;
    let mut prk = [0u8; 32];
    extract(&[], &shared, &mut prk).ok()?;
    let mut key = [0u8; PACKET_KEY_BYTES];
    expand(&prk, &[], &mut key).ok()?;
    let mut fragment = sealed.to_vec();
    // One packet, one key: the counter starts where the sender did.
    Ctr64Be::new(&key, &[0u8; 16]).apply(&mut fragment);
    crate::crypto::wipe::wipe(&mut shared);
    crate::crypto::wipe::wipe(&mut prk);
    crate::crypto::wipe::wipe(&mut key);
    Some(Opened { ack: ack.to_vec(), fragment })
}
