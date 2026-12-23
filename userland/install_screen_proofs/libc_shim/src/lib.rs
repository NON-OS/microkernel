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

//! The real nonos_libc, for its types, with what the installer asks a
//! machine before it draws answered here: a release boot with every proof
//! checked, and a clock that stands still, so the rate on the writing screen
//! is the same in every frame. The other calls are mounted but a frame
//! reaches none of them.

pub use real_libc::*;

/// Milliseconds of uptime, always the same.
pub fn mk_time_millis() -> i64 {
    100_000
}

const fn hash(seed: u8) -> [u8; 32] {
    let mut out = [0; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = seed.wrapping_mul(37).wrapping_add((i as u8).wrapping_mul(59));
        i += 1;
    }
    out
}

pub fn attest_status_into(out: &mut AttestStatus) -> i64 {
    *out = AttestStatus {
        zk_verified: ZK_STARK,
        kernel_sig_ok: 1,
        secure_boot: 1,
        zk_attestation_ok: 1,
        kernel_blake3: hash(1),
        program_hash: hash(1),
    };
    0
}

pub fn mk_attest_policy() -> Option<AttestPolicy> {
    let tree = |seed, epoch| Some(PolicyTree { root: hash(seed), epoch, depth: 4 });
    Some(AttestPolicy { kernel: tree(2, 41), capsule: tree(3, 57) })
}

/// Sixty-three capsules of the vendor's.
pub fn mk_attest_entries(out: &mut [u8]) -> i64 {
    let len = 63 * ATTEST_ENTRY_LEN;
    out[..len].fill(0);
    len as i64
}

pub fn machine_key(_label: &[u8]) -> Result<[u8; 32], i64> {
    Ok([0; 32])
}

pub mod boot_attest {
    pub use real_libc::boot_attest::*;

    /// A loader the TPM measured.
    pub fn boot_attest() -> Option<BootAttest> {
        let (measurement, root) = (super::hash(5), super::hash(6));
        Some(BootAttest::Measured(AdmittedLoader { measurement, root, epoch: 12 }))
    }
}
