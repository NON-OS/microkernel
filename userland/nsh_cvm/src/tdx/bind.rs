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

//! What a TDX quote carries for one nsh/1 handshake. The guest asks
//! its TDX module for a report whose REPORTDATA is the 64 bytes below, so the
//! quote answers this handshake challenge (docs/nsh/nsh-v1-attest.md,
//! "The challenge"), which already names the session and the host keys.

use sha2::{Digest, Sha512};

/// The label, with its terminating zero, as the other nsh/1 labels.
pub const LABEL: &[u8] = b"nsh/1 tdx report\0";

/// REPORT_DATA = SHA-512("nsh/1 tdx report\0" || challenge).
pub fn report_data(challenge: &[u8; 32]) -> [u8; 64] {
    let mut h = Sha512::new();
    h.update(LABEL);
    h.update(challenge);
    h.finalize().into()
}
