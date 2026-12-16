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

//! What the gate phase times its calls on: the MAC key, the call count, the
//! hot syscalls, an application token, and the two linear lookups the
//! registry used before its hash, kept verbatim as the `before` rows.

use crate::capabilities::bits::caps_to_bits;
use crate::capabilities::token::material::{mac64, token_material};
use crate::capabilities::{Capability, CapabilityToken};
use crate::syscall::abi::REGISTRY;
use crate::syscall::numbers::SyscallNumber;

const KEY: [u8; 32] = [0x5a; 32];
pub(super) const CALLS: u32 = 2_000_000;

pub(super) fn old_lookup_id(id: u64) -> Option<SyscallNumber> {
    for slice in REGISTRY {
        for entry in *slice {
            if entry.id == id {
                return Some(entry.variant);
            }
        }
    }
    None
}

pub(super) fn old_lookup_name(id: u64) -> Option<&'static str> {
    for slice in REGISTRY {
        for entry in *slice {
            if entry.id == id {
                return Some(entry.name);
            }
        }
    }
    None
}

fn ct_eq_64(a: &[u8; 64], b: &[u8; 64]) -> bool {
    a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub(crate) fn verify_token(t: &CapabilityToken) -> bool {
    if !crate::capabilities::token::has_expiry_word(t) {
        return false;
    }
    let mat = token_material(t, caps_to_bits(&t.permissions));
    ct_eq_64(&mac64(&KEY, &mat), &t.signature)
}

pub(super) fn app_token() -> CapabilityToken {
    let mut t = CapabilityToken::with_caps(&[
        Capability::CoreExec,
        Capability::IPC,
        Capability::Memory,
        Capability::FileSystem,
        Capability::GraphicsDisplayQuery,
        Capability::GraphicsSurfaceCreate,
        Capability::GraphicsSurfaceMap,
        Capability::GraphicsPresent,
    ]);
    t.owner_module = 42;
    t.nonce = 0x1234;
    let mat = token_material(&t, caps_to_bits(&t.permissions));
    t.signature = mac64(&KEY, &mat);
    t
}

pub(super) const HOT: [SyscallNumber; 7] = [
    SyscallNumber::MkSurfacePresent,
    SyscallNumber::MkInputEventDrain,
    SyscallNumber::MkIpcSend,
    SyscallNumber::MkIpcRecv,
    SyscallNumber::MkFutexWait,
    SyscallNumber::MkFutexWake,
    SyscallNumber::MkTimeMonotonic,
];
