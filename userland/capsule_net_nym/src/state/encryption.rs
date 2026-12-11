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
//! The key messages to this client are sealed to: the encryption half of
//! its Nym address, beside the identity half the gateway knows it by.
//!
//! Generated on first use and never persisted, as the identity is: an
//! address lasts as long as the boot, so two boots of one machine cannot be
//! linked by it. A city that wants to be found gives its address out again.

use spin::Mutex;

use crate::crypto::{fill_random, x25519_public};

static KEY: Mutex<Option<EncryptionKey>> = Mutex::new(None);

/// Not `Copy`: every copy of the secret is a value whose drop wipes it.
#[derive(Clone)]
pub struct EncryptionKey {
    pub secret: [u8; 32],
    pub public: [u8; 32],
}

impl Drop for EncryptionKey {
    fn drop(&mut self) {
        crate::crypto::wipe::wipe(&mut self.secret);
    }
}

/// The key, generating one if there is none yet, or why none could be
/// made. A half-made key is wiped as it drops.
pub fn client_encryption() -> Result<EncryptionKey, &'static str> {
    let mut slot = KEY.lock();
    if let Some(key) = slot.as_ref() {
        return Ok(key.clone());
    }
    let mut key = EncryptionKey { secret: [0u8; 32], public: [0u8; 32] };
    fill_random(&mut key.secret).map_err(|_| "no randomness for the encryption key")?;
    x25519_public(&key.secret, &mut key.public)
        .map_err(|_| "the encryption key has no public half")?;
    *slot = Some(key.clone());
    Ok(key)
}
