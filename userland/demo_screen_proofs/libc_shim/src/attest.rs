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

//! The attestation calls, as the scene of the test has them: by default every
//! process admitted under a proof, the checks of the boot passed, and no
//! signed document, since the host has no TPM to sign one.

use crate::machine::procs;
use crate::scene;

#[path = "../../../libc/src/attest_policy.rs"]
mod attest_policy;
pub use attest_policy::{parse_attest_policy, AttestPolicy, PolicyTree, ATTEST_POLICY_LEN};

pub const ATTEST_ENTRY_LEN: usize = 45;
/// What `zk_verified` says the loader checked, as the real libc names it.
pub const ZK_STARK: u8 = 1;
pub const ZK_PATH_ONLY: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct AttestStatus {
    pub zk_verified: u8,
    pub kernel_sig_ok: u8,
    pub secure_boot: u8,
    pub zk_attestation_ok: u8,
    pub kernel_blake3: [u8; 32],
    pub program_hash: [u8; 32],
}

pub fn mk_attest_status(out: *mut AttestStatus) -> i64 {
    let Some(s) = scene::get(|s| s.status) else { return -1 };
    // SAFETY: the caller hands a writable AttestStatus, as the real call requires.
    unsafe { crate::user_mem::put(out as usize, s) };
    0
}

pub fn mk_attest_policy() -> Option<AttestPolicy> {
    scene::get(|s| s.policy)
}

/// Pid big-endian, the measurement, the mask big-endian, the authority (0:
/// admitted under a proof).
pub fn mk_attest_entries(out: &mut [u8]) -> i64 {
    let all = entries();
    if all.len() > out.len() {
        return -12;
    }
    out[..all.len()].copy_from_slice(&all);
    all.len() as i64
}

/// The registry of the scene: the firmware tables, then every process the
/// scene gives an authority.
pub fn entries() -> Vec<u8> {
    let listed = scene::get(|s| s.procs.clone());
    let admitted: Vec<(u32, u64, u8)> = match listed.is_empty() {
        true => procs().iter().map(|p| (p.0, p.2, 0)).collect(),
        false => {
            let by = |p: &scene::Proc| p.3.map(|a| (p.0, p.2, a));
            core::iter::once((0, 0, 0)).chain(listed.iter().filter_map(by)).collect()
        }
    };
    admitted.into_iter().flat_map(|(pid, mask, by)| entry(pid, mask, by)).collect()
}

fn entry(pid: u32, mask: u64, authority: u8) -> [u8; ATTEST_ENTRY_LEN] {
    let mut e = [0; ATTEST_ENTRY_LEN];
    e[0..4].copy_from_slice(&pid.to_be_bytes());
    e[4..36].copy_from_slice(&scene::digest(1000 + pid));
    e[36..44].copy_from_slice(&mask.to_be_bytes());
    e[44] = authority;
    e
}

pub fn mk_attest_doc(challenge: &[u8; 32], out: &mut [u8]) -> i64 {
    let doc = match scene::get(|s| s.document) {
        Ok(make) => make(challenge),
        Err(errno) => return errno,
    };
    out[..doc.len()].copy_from_slice(&doc);
    doc.len() as i64
}
