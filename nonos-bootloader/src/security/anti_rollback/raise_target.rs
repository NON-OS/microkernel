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

//! When the TPM floor rises. The counter cannot go back, so a new kernel that
//! never comes up must not close the way to the one before it. The sign that
//! an index came up is the floor shadow: the kernel raises it only after it
//! has opened the data volume. Pure.

/// The floor this boot raises the TPM to, for a kernel of `index`. Without a
/// shadow there is no sign to wait for, and a profile that needs the TPM floor
/// does not wait: both rise at once. Never above `index`, which is signed; the
/// shadow is not.
pub fn raise_target(shadow: Option<u64>, index: u64, profile_requires_tpm: bool) -> u64 {
    match shadow {
        Some(came_up) if !profile_requires_tpm => came_up.min(index),
        _ => index,
    }
}
