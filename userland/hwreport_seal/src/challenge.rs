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

//! The challenge a hardware report is quoted under.

/// Separates this challenge from every other one the TPM is asked to quote.
pub const DOMAIN: &[u8] = b"NONOS.hwreport.quote.v1";

/// BLAKE3(DOMAIN | report): the 32 bytes mk_attest_doc takes as its challenge.
pub fn challenge(report: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(DOMAIN).update(report);
    *h.finalize().as_bytes()
}
