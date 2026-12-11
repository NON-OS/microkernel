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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! The rows of the proof panel: one for every program running, with what it was
//! started with and what the attestation registry measured it as.

use alloc::string::String;
use alloc::vec::Vec;

use super::City;

/// One running program as the proof panel shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofRow {
    pub pid: u32,
    pub name: String,
    /// The capabilities it holds, as the registry or the table gave them.
    pub caps: u64,
    /// Its measurement, or None when the registry had no entry for it: a
    /// program with nothing measured is shown as unmeasured, never as a
    /// digest of zeros.
    pub digest: Option<[u8; 32]>,
}

/// A row for every program the city shows running, in pid order.
pub fn proof_rows(city: &City) -> Vec<ProofRow> {
    let mut rows: Vec<ProofRow> = city
        .capsules
        .iter()
        .filter(|c| c.exited_ms.is_none())
        .map(|c| ProofRow {
            pid: c.pid,
            name: c.name.clone(),
            caps: c.caps,
            digest: (c.measurement != [0; 32]).then_some(c.measurement),
        })
        .collect();
    rows.sort_by_key(|r| r.pid);
    rows
}

/// The first `n` bytes of a digest as lower-case hex, for a column too
/// narrow for all of it.
pub fn digest_prefix(digest: &[u8; 32], n: usize) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(2 * n);
    for b in digest.iter().take(n) {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 0xf)] as char);
    }
    out
}
