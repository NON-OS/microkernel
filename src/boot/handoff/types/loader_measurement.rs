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

//! The module kind for the measurement a loader takes of itself, beside
//! those of boot_evidence. Shared with the `Module::kind` of the Apple
//! first stage.

/// The 32-byte measurement a loader took of itself, for one the kernel
/// cannot hash by Authenticode: the Apple first stage, whose bytes change
/// once it relocates (nonos_boot_measure::apple_stage).
pub const MODULE_KIND_LOADER_MEASUREMENT: u32 = 11;
