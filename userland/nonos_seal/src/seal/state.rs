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

//! Keep and wipe the key and its persistent nonce counter.

use core::sync::atomic::{compiler_fence, Ordering};

use super::{open, seal, SealError, NONCE_LEN};

/// A per-key nonce sequencer. The 96-bit nonce is a monotonic counter, so no
/// two seals under one key ever share a nonce, the property Poly1305 security
/// depends on. Persist `next` alongside the ciphertext; on reload, continue
/// from it so a nonce is never replayed across reboots.
pub struct SealState {
    key: [u8; 32],
    next: u64,
}

impl SealState {
    /// Start the nonce sequence at the persisted next counter.
    pub fn new(key: [u8; 32], next: u64) -> Self {
        Self { key, next }
    }

    /// The next counter value that will be used, for persisting alongside the
    /// blob so nonces do not repeat after a reboot.
    pub fn counter(&self) -> u64 {
        self.next
    }

    /// Seal with the next fresh nonce, advancing the counter. Fails closed if
    /// the counter would wrap, rather than reuse a nonce.
    pub fn seal_next(
        &mut self,
        aad: &[u8],
        plaintext: &[u8],
        out: &mut [u8],
    ) -> Result<(u64, usize), SealError> {
        let counter = self.next;
        let mut nonce = [0u8; NONCE_LEN];
        nonce[4..].copy_from_slice(&counter.to_le_bytes());
        let n = seal(&self.key, &nonce, aad, plaintext, out)?;
        self.next = counter.checked_add(1).ok_or(SealError::NonceExhausted)?;
        Ok((counter, n))
    }

    /// Open a blob sealed at `counter` by this key.
    pub fn open_at(
        &self,
        counter: u64,
        aad: &[u8],
        sealed: &[u8],
        out: &mut [u8],
    ) -> Result<usize, SealError> {
        let mut nonce = [0u8; NONCE_LEN];
        nonce[4..].copy_from_slice(&counter.to_le_bytes());
        open(&self.key, &nonce, aad, sealed, out)
    }
}

impl Drop for SealState {
    fn drop(&mut self) {
        for b in self.key.iter_mut() {
            // SAFETY: volatile write so the key wipe is not optimized out.
            unsafe { core::ptr::write_volatile(b, 0) };
        }
        compiler_fence(Ordering::SeqCst);
    }
}
