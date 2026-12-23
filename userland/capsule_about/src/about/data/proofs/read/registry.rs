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

//! The attestation registry, byte for byte as the kernel folds it.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{mk_attest_entries, ATTEST_ENTRY_LEN};

/// The kernel keeps at most this many entries.
pub(super) const MAX_ENTRIES: usize = 256;

pub(super) struct Entry {
    pub(super) pid: u32,
    pub(super) measurement: [u8; 32],
    pub(super) caps: u64,
    pub(super) authority: u8,
}

/// `None` when the kernel refused the read or answered a length that is not
/// a whole number of entries.
pub(super) fn bytes() -> Option<Vec<u8>> {
    let mut buf = vec![0u8; MAX_ENTRIES * ATTEST_ENTRY_LEN];
    let len = usize::try_from(mk_attest_entries(&mut buf)).ok()?;
    if len > buf.len() || !len.is_multiple_of(ATTEST_ENTRY_LEN) {
        return None;
    }
    buf.truncate(len);
    Some(buf)
}

/// The root the kernel folds over these entries and has the TPM sign.
pub(super) fn root() -> Option<[u8; 32]> {
    bytes().map(|b| nsh_attest::steps::fold(&b))
}

/* Pid big-endian, the measurement, the mask big-endian, the authority. */
pub(super) fn entries(bytes: &[u8]) -> Vec<Entry> {
    let one = |e: &[u8]| {
        Some(Entry {
            pid: u32::from_be_bytes(e.get(..4)?.try_into().ok()?),
            measurement: e.get(4..36)?.try_into().ok()?,
            caps: u64::from_be_bytes(e.get(36..44)?.try_into().ok()?),
            authority: *e.get(44)?,
        })
    };
    bytes.chunks_exact(ATTEST_ENTRY_LEN).filter_map(one).collect()
}

/// Each entry as its pid and the authority that admitted it.
pub fn admissions() -> Option<Vec<(u32, u8)>> {
    Some(entries(&bytes()?).iter().map(|e| (e.pid, e.authority)).collect())
}

/// Each program as its pid and the mask it was admitted with.
pub fn admitted_caps() -> Option<Vec<(u32, u64)>> {
    Some(entries(&bytes()?).iter().map(|e| (e.pid, e.caps)).collect())
}
