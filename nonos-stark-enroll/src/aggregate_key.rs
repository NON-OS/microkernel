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

//! The key of a kept boot aggregate (aggregate.rs): what a proof on disk
//! answers for, so one is made again exactly when any of it changed.

use nonos_stark_set::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};

use super::EPOCH;

/// What a kept proof answers for: the parameters, the prover and every
/// manifest, its length before its bytes so no two sets share a key.
pub fn key(manifests: &[&[u8]]) -> [u8; 32] {
    key_with(manifests, &prover())
}

/// The prover: the blake3 of this tool's own bytes, so any change to the code
/// that proves, stark-core or the kernel's check, makes the proof again. All
/// ones when the tool cannot read itself, which no key ever had.
pub fn prover() -> [u8; 32] {
    static PROVER: std::sync::OnceLock<[u8; 32]> = std::sync::OnceLock::new();
    *PROVER.get_or_init(|| {
        let bytes = std::env::current_exe().and_then(std::fs::read);
        bytes.map(|b| *blake3::hash(&b).as_bytes()).unwrap_or([0xff; 32])
    })
}

pub fn key_with(manifests: &[&[u8]], prover: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(b"NONOS-BOOT-AGGREGATE-v1");
    h.update(prover);
    for p in [
        LOG_ROUNDS as u64,
        N_QUERIES as u64,
        u64::from(GRIND_BITS),
        u64::from(EXTRA_BLOWUP_BITS),
        EPOCH,
    ] {
        h.update(&p.to_le_bytes());
    }
    for m in manifests {
        h.update(&(m.len() as u64).to_le_bytes());
        h.update(m);
    }
    *h.finalize().as_bytes()
}
