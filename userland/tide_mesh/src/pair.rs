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

//! Two machines that are paired: a name both hold, a door that admits
//! the other machine alone, and a sealed frame each way. A frame is four
//! length bytes, then ChaCha20-Poly1305 of a kind byte and a body, the
//! frames of a direction counted by both sides (`nsh_crypto`). A frame
//! that does not open ends the direction: nothing after it opens.

use alloc::vec;
use alloc::vec::Vec;

use nonos_seal::TAG_LEN;
use nsh_crypto::{Opener, Sealer};

use crate::keys::Keys;
use crate::link::{Addr, Door, Seen};
use crate::MeshError;

pub struct Pair {
    id: [u8; 32],
    door: Door,
    send: Sealer,
    recv: Opener,
}

/// What a pairing machine does next: a message to send, and the pair once
/// the last digit is proved.
pub struct Step {
    pub say: Option<Vec<u8>>,
    pub pair: Option<Pair>,
}

impl Pair {
    /// The pair of `keys`, for the machine that showed the code or the
    /// one it was typed on.
    pub(crate) fn new(keys: Keys, door: Door, shows: bool) -> Pair {
        let Keys { shows: a, types: b, id, .. } = keys;
        let (send, recv) = if shows { (a, b) } else { (b, a) };
        Pair { id, door, send: Sealer::new(send), recv: Opener::new(recv) }
    }

    /// The name of the pair, the same on both machines.
    pub fn id(&self) -> &[u8; 32] {
        &self.id
    }

    /// The link-local address of the other machine.
    pub fn peer(&self) -> Option<Addr> {
        self.door.peer()
    }

    /// A sealed frame of `kind` holding `body`, to send to the peer with
    /// the hop limit `HOPS`.
    pub fn seal(&mut self, kind: u8, body: &[u8]) -> Result<Vec<u8>, MeshError> {
        let inner = [&[kind][..], body].concat();
        let len = u32::try_from(inner.len() + TAG_LEN).map_err(|_| MeshError::Damaged)?;
        let mut out = vec![0u8; 4 + inner.len() + TAG_LEN];
        out[..4].copy_from_slice(&len.to_le_bytes());
        self.send.seal(len.to_le_bytes(), &inner, &mut out[4..]).map_err(|_| MeshError::Damaged)?;
        Ok(out)
    }

    /// The kind and the body of a frame that came as `seen`.
    pub fn open(&mut self, seen: &Seen, frame: &[u8]) -> Result<(u8, Vec<u8>), MeshError> {
        self.door.admit(seen)?;
        let (len, sealed) = frame.split_first_chunk::<4>().ok_or(MeshError::Damaged)?;
        let mut out = vec![0u8; sealed.len().saturating_sub(TAG_LEN)];
        let n = self.recv.open(*len, sealed, &mut out).map_err(|_| MeshError::Damaged)?;
        out.truncate(n);
        match out.split_first() {
            Some((kind, body)) => Ok((*kind, body.to_vec())),
            None => Err(MeshError::Damaged),
        }
    }
}
