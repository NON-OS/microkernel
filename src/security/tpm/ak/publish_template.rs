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

//! The template of a publish key (ADR 0003): the template of the machine
//! key with a unique field derived from the developer key of one app. One
//! TPM, one owner seed and one developer key give one key on every boot,
//! nothing stored; two apps give two keys; a clear of the owner ends them.

use alloc::vec::Vec;

use super::template::with_unique;

/// The context the unique field is derived under. A verifier holds only the
/// point the TPM made from it, never this value.
pub(in crate::security::tpm) const KEY_CONTEXT: &str = "NONOS publish attestation key v1";

/// The unique x of the publish key of `app_key`.
pub(in crate::security::tpm) fn publish_unique(app_key: &[u8; 32]) -> [u8; 32] {
    blake3::derive_key(KEY_CONTEXT, app_key)
}

/// `TPM2B_PUBLIC` of the publish key of `app_key`.
pub(in crate::security::tpm) fn publish_template(app_key: &[u8; 32]) -> Vec<u8> {
    with_unique(&publish_unique(app_key))
}
