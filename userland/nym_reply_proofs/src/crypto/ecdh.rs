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

//! X25519, which the capsule asks the kernel for, from the reference crate.

use super::types::CryptoError;
use x25519_dalek::{PublicKey, StaticSecret};

pub fn x25519_public(private: &[u8; 32], out: &mut [u8; 32]) -> Result<(), CryptoError> {
    out.copy_from_slice(PublicKey::from(&StaticSecret::from(*private)).as_bytes());
    Ok(())
}

pub fn x25519_shared(
    private: &[u8; 32],
    public: &[u8; 32],
    out: &mut [u8; 32],
) -> Result<(), CryptoError> {
    let shared = StaticSecret::from(*private).diffie_hellman(&PublicKey::from(*public));
    out.copy_from_slice(shared.as_bytes());
    Ok(())
}
