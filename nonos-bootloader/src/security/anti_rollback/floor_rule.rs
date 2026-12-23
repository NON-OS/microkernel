// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What the rollback floor is on this machine. The floor is the protected TPM
//! pair's (tpm_nv) and the floor shadow's, the highest rollback index this
//! installation accepted, kept in plain text on the data volume
//! (NKA-2026-006): `max(TPM floor, shadow)`. The shadow restores the floor a
//! TPM clear or a deleted pair started again at 0, so only an older kernel is
//! refused after one. It is unauthenticated, and whoever can write the disk
//! can lower or erase it; against a party who both clears the TPM and edits
//! the disk it holds nothing, and the platform offers no store that would.
//!
//! Without a readable TPM floor a profile that requires a TPM refuses to
//! boot, as before; any other boots, held to the shadow when there is one,
//! and says the TPM protection is off.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Floor {
    /// The floor the image's rollback index must reach: the TPM's, raised to
    /// the shadow when the shadow is higher.
    Held(u64),
    /// No readable TPM floor, and the profile allows that: the shadow alone
    /// holds the image, shown.
    ShadowOnly(u64),
    /// No readable TPM floor, and the profile requires one: the boot stops.
    Refuse,
    /// No readable TPM floor and no shadow, and the profile allows that: no
    /// floor, shown.
    Unprotected,
}

/// Whether the shadow is all that holds a kernel back: the TPM gives no floor,
/// or one still at 0, which refuses nothing.
pub fn disk_alone(tpm: Option<u64>, shadow: Option<u64>) -> bool {
    match (tpm, shadow) {
        (None, Some(_)) => true,
        (Some(0), Some(s)) => s > 0,
        _ => false,
    }
}

/// `tpm` is what the protected pair gave, `None` without a TPM or when the
/// read failed; `shadow` is the data volume's floor shadow, `None` when the
/// disk holds none.
pub fn floor_rule(tpm: Option<u64>, shadow: Option<u64>, profile_requires_tpm: bool) -> Floor {
    match (tpm, shadow) {
        (Some(t), s) => Floor::Held(t.max(s.unwrap_or(0))),
        (None, _) if profile_requires_tpm => Floor::Refuse,
        (None, Some(s)) => Floor::ShadowOnly(s),
        (None, None) => Floor::Unprotected,
    }
}
