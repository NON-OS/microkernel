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

//! Check a device proof against the verifier challenge, trusted roots and day.

use super::device_step::device;
use super::refusal::Refusal;
use crate::machine::{machine_ctx, machine_scope};
use crate::machine_bundle::parse_machine;
use crate::trust::Trust;

/// What a machine bundle that verifies says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MachineVerdict {
    /// Challenge supplied by the verifier.
    pub nonce: [u8; 32],
    /// The device tag under this nonce: one device, one tag per nonce.
    pub tag: [u64; 4],
    /// The running capsule trailers the bundle reports, none of them proven.
    pub capsules: usize,
}

/// Refuse malformed bundles, stale challenges, untrusted roots and invalid proofs.
pub fn verify_machine(
    bundle: &[u8],
    challenge: &[u8; 32],
    pins: &Trust,
    day: u64,
) -> Result<MachineVerdict, Refusal> {
    let b = parse_machine(bundle).ok_or(Refusal::Format)?;
    if &b.nonce != challenge {
        return Err(Refusal::DeviceBinding);
    }
    let tag = device(b.device, &machine_ctx(&b.nonce), machine_scope(&b.nonce), day, pins)?;
    Ok(MachineVerdict { nonce: b.nonce, tag, capsules: b.capsules })
}
