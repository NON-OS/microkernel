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
//! What the kernel spawn of engine.tide grants beyond its required
//! capabilities, held apart from the spawn so `kernel_proofs` reads the
//! same definition when it builds the effective token of Tide.

use crate::capabilities::Capability;

/// DriveModels, the right to read the models drive (MkDriveRead, role 2),
/// for a development kernel alone: only a development seal puts it in
/// The manifest of Tide (CAPSULE_DEV_OPTIONAL_CAPS), until the release trust set
/// is sealed again with it.
pub(crate) const fn dev_drive_models() -> u64 {
    if cfg!(feature = "nonos-dev-attest") {
        Capability::DriveModels.bit()
    } else {
        0
    }
}
