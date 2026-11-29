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

//! The sealed index: which generation each slot holds, so an entry blob is
//! loaded only if it is the latest one enrolled in its slot.
//!
//! Without it, an older blob put back for a token the person had replaced
//! or removed would load beside the newer entries. The index is sealed like
//! the entries and kept beside them.
//!
//! Residual, stated rather than hidden: putting back the whole store as it
//! was, blobs and index together, is not caught. That needs a write to
//! /data/shell/git-cred, which only desktop_shell has (capsule_vfs owned
//! trees). A keyring-wide counter in the TPM's NV store would catch it, and
//! the store moves onto one when it exists. Until then a token removed here
//! must also be revoked at the forge, as the panel says.
//!
//! A generation is never used twice: `next` only grows, so a slot emptied
//! and enrolled again gets a generation no earlier blob carries.
//!
//! Layout (version 1): `1 | next u32 | generation u32 × SLOTS`, a slot's
//! generation 0 meaning empty.

use alloc::vec::Vec;

use crate::table::SLOTS;

const VERSION: u8 = 1;

/// The generation each slot holds (0 for an empty slot), and the next one
/// to hand out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Index {
    pub next: u32,
    pub slots: [u32; SLOTS],
}

impl Default for Index {
    fn default() -> Self {
        Index { next: 1, slots: [0; SLOTS] }
    }
}

impl Index {
    pub const LEN: usize = 1 + 4 + 4 * SLOTS;

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::LEN);
        out.push(VERSION);
        out.extend_from_slice(&self.next.to_le_bytes());
        for g in self.slots {
            out.extend_from_slice(&g.to_le_bytes());
        }
        out
    }

    /// The index `bytes` hold, or None for any other layout, or one where a
    /// slot claims a generation not yet handed out.
    pub fn decode(bytes: &[u8]) -> Option<Index> {
        if bytes.len() != Self::LEN || bytes[0] != VERSION {
            return None;
        }
        let next = u32::from_le_bytes(bytes[1..5].try_into().ok()?);
        let mut slots = [0u32; SLOTS];
        for (g, chunk) in slots.iter_mut().zip(bytes[5..].chunks_exact(4)) {
            *g = u32::from_le_bytes(chunk.try_into().ok()?);
        }
        if next == 0 || slots.iter().any(|&g| g >= next) {
            return None;
        }
        Some(Index { next, slots })
    }

    /// A fresh generation for `slot`, or None once the counter is spent.
    pub fn issue(&mut self, slot: usize) -> Option<u32> {
        let g = self.next;
        self.next = g.checked_add(1)?;
        self.slots[slot] = g;
        Some(g)
    }
}
