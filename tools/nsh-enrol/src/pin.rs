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

//! The `--files-sha256` pin of the loose trust files an `nsh` client takes
//! in place of a signed client policy: SHA-256 of `nsh-client-files/1` and
//! a NUL, then each file in the order `nsh` reads them (every
//! `--authority`, the `--releases`, every `--revoked-enrol`), as its length
//! in eight little-endian bytes and its bytes.

const LABEL: &[u8] = b"nsh-client-files/1\0";

/// The pin of `files`, given in the order `nsh` reads them.
pub fn files_pin(files: &[&[u8]]) -> [u8; 32] {
    let mut h = nonos_hash::Sha256::new();
    h.update(LABEL);
    for f in files {
        h.update(&(f.len() as u64).to_le_bytes());
        h.update(f);
    }
    h.finalize()
}
