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

//! `GicInfo`: a GIC version, distributor base and redistributor or CPU
//! interface base as found in the device tree.

use super::version::GicVersion;

#[derive(Debug, Clone, Copy)]
pub struct GicInfo {
    pub version: GicVersion,
    pub dist_base: u64,
    // GICv3: redistributor base. GICv2: CPU interface base.
    pub redist_or_cpu_base: u64,
}
