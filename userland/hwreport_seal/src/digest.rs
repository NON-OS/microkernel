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

//! The digest a hardware receipt is sent under: the one the person approves
//! on the console (MkSendConsentAsk) and the carrier takes the approval for
//! (MkSendConsentTake) before the receipt leaves the machine.

/// Separates the send digest from the quote challenge and every other hash.
pub const SEND_DOMAIN: &[u8] = b"NONOS.hwreport.send.v1";

/// BLAKE3(SEND_DOMAIN | bundle): over the whole sealed bundle, so the
/// approval covers the report and its quote together.
pub fn digest(bundle: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(SEND_DOMAIN).update(bundle);
    *h.finalize().as_bytes()
}
