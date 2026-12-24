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

use crate::attest_policy::{parse_attest_policy, AttestPolicy, ATTEST_POLICY_LEN};
use crate::syscall::{
    call_raw, N_MK_ATTEST_DOC, N_MK_ATTEST_ENTRIES, N_MK_ATTEST_POLICY, N_MK_ATTEST_STATUS,
    N_MK_LOG_TAIL,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct AttestStatus {
    /// What the loader says it checked of the kernel. 0: nothing.
    /// ZK_STARK: its Merkle path and its STARK proof. ZK_PATH_ONLY: the path
    /// alone, or a loader that does not say which.
    pub zk_verified: u8,
    pub kernel_sig_ok: u8,
    pub secure_boot: u8,
    pub zk_attestation_ok: u8,
    /// The hash the loader took of the kernel it started.
    pub kernel_blake3: [u8; 32],
    /// The hash of the kernel the proof was checked for.
    pub program_hash: [u8; 32],
}

pub const ZK_STARK: u8 = 1;
pub const ZK_PATH_ONLY: u8 = 2;

pub extern "C" fn mk_attest_status(out: *mut AttestStatus) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_ATTEST_STATUS, [out as u64, 0, 0, 0, 0, 0]) }
}

/// The roots, depths and epochs the gates of this machine check against. Needs no
/// capability: every value names the release, none the machine. `None` if the
/// call failed or the record did not parse.
pub fn mk_attest_policy() -> Option<AttestPolicy> {
    let mut buf = [0u8; ATTEST_POLICY_LEN];
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    let rc = unsafe {
        call_raw(N_MK_ATTEST_POLICY, [buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0, 0])
    };
    if rc != ATTEST_POLICY_LEN as i64 {
        return None;
    }
    parse_attest_policy(&buf)
}

/// Errno the kernel returns when it will not attest: no TPM, or a capsule
/// registry it could not complete. It is deliberately the same value for both,
/// so a caller cannot probe the state of the machine through the failure code.
pub const ATTEST_DOC_REFUSED: i64 = -1;

/// Errno the kernel returns when documents are being asked for faster than
/// it makes them (a burst of four, then one a second, for the whole
/// machine): ask again later.
pub const ATTEST_DOC_PACED: i64 = -11;

/// Ask the machine for a signed statement of what it is running.
///
/// The challenge is folded into the qualifying data the TPM signs, which is what
/// stops a document being replayed: a verifier supplies its own and checks it
/// comes back. Returns the encoded document length, or a negative errno. On
/// overflow the length is not returned, so a caller sizes generously and reads
/// the length rather than probing upward to learn how much is running.
pub fn mk_attest_doc(challenge: &[u8; 32], out: &mut [u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe {
        call_raw(
            N_MK_ATTEST_DOC,
            [challenge.as_ptr() as u64, out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0],
        )
    }
}

/// Bytes per entry: pid, measurement, capability mask, authority.
pub const ATTEST_ENTRY_LEN: usize = 45;

/// Read the capsule entries the attestation registry root folds.
///
/// A signed root is a digest of these, so a verifier recomputes it from them
/// and, if it matches, knows which programs were running and what each was
/// permitted to do. Without them the signature is over a number nobody can
/// interpret. Carries no authority: altering an entry produces a set that no
/// longer folds to the signed root, which is exactly what the verifier checks.
/// Returns the bytes written, or a negative errno. A buffer too small is
/// refused without saying how short, so size for the whole registry.
pub fn mk_attest_entries(out: &mut [u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe {
        call_raw(N_MK_ATTEST_ENTRIES, [out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0, 0])
    }
}

/// The last of what the kernel wrote to its serial console, oldest first, as
/// much as fits in `out`: the lines a serial cable would show, for a machine
/// without a serial port. Needs AttestRead. Returns the bytes written, or a
/// negative errno.
pub fn mk_log_tail(out: &mut [u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_LOG_TAIL, [out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0, 0]) }
}

// SAFETY: AttestStatus is repr(C) of u8 fields and byte arrays only: any bytes are a value.
unsafe impl crate::slice::out::Plain for AttestStatus {}

/// The attestation status of the boot: by value, or into the `out` of the caller.
pub fn attest_status() -> Result<AttestStatus, i64> {
    crate::slice::out::out_value(N_MK_ATTEST_STATUS, [0; 6], 0)
}
pub fn attest_status_into(out: &mut AttestStatus) -> i64 {
    crate::slice::out::out_into(N_MK_ATTEST_STATUS, [0; 6], 0, out)
}
