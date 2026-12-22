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

//! The words of the syscall_gate target: a token from capability bits, the
//! input words, and the number decode held to the registry.

use kernel_proofs::capabilities::bits::{bits_to_caps, caps_to_bits};
use kernel_proofs::capabilities::{Capability, CapabilityToken};
use kernel_proofs::syscall::abi::REGISTRY;
use kernel_proofs::syscall::numbers::SyscallNumber;

/// A token holding exactly the capabilities `bits` names, nothing else set.
pub fn token(bits: u64) -> CapabilityToken {
    CapabilityToken {
        owner_module: 0,
        permissions: bits_to_caps(bits),
        expires_at_ms: None,
        nonce: 0,
        signature: [0u8; 64],
        token_id: 0,
        subject_capsule_id: 0,
        subject_asid: 0,
        subject_measurement: [0u8; 32],
        boot_session_nonce: [0u8; 16],
        revocation_epoch: 0,
        delegation_depth: 0,
    }
}

/// The bits of Network alone.
pub fn network() -> u64 {
    caps_to_bits(&[Capability::Network])
}

/// The first eight bytes of `b` as a little-endian word.
pub fn word(b: &[u8]) -> u64 {
    let mut w = [0u8; 8];
    w.copy_from_slice(&b[..8]);
    u64::from_le_bytes(w)
}

/// The number `id` decodes to, held to be the entry the registry names.
pub fn decode(id: u64) -> Option<SyscallNumber> {
    let found = SyscallNumber::from_u64(id);
    let mut named = REGISTRY.iter().flat_map(|d| d.iter()).filter(|e| e.id == id);
    match (found, named.next()) {
        (None, None) => None,
        (Some(v), Some(first)) => {
            assert!(v == first.variant, "decode of {id:#x} is not the registry's entry");
            assert!(named.all(|e| e.variant == v), "two registry entries share {id:#x}");
            Some(v)
        }
        _ => panic!("decode and the registry disagree on {id:#x}"),
    }
}
