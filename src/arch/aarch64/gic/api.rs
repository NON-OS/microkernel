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

//! GIC bring-up entry points: `init_gic` picks GICv2 or GICv3 and starts the
//! distributor and boot CPU, and `init_gic_cpu` starts the half of a secondary.

use super::device::Gic;
use super::select::select;
use super::state::{cpu_base, dist_base, set_layout, version};
use super::version::GicVersion;
use super::{announce, sysregs, v2};

/// Choose the GIC (see `select`), then bring up its distributor and the boot
/// The half of CPU. `cpu` is GICv2 CPU interface and `redist` GICv3
/// redistributor region; each is ignored by the other version.
///
/// # Safety
/// `dist`, and `cpu` (GICv2) or `redist` (GICv3), are the GIC register
/// windows as the device tree gives them, reachable in the boot device
/// window as device memory for the life of the kernel. Every GIC register
/// access the module makes later is inside them.
pub unsafe fn init_gic(
    described: Option<GicVersion>,
    dist: u64,
    cpu: u64,
    redist: u64,
) -> Result<GicVersion, &'static str> {
    let version = select(described, sysregs::present())?;
    set_layout(version, dist, cpu, redist);
    announce::chosen(version, dist, cpu, redist);
    match version {
        GicVersion::V3 => Gic::new(dist).init()?,
        GicVersion::V2 => v2::init(dist, cpu)?,
    }
    Ok(version)
}

/// The calling CPU half of the GIC, for secondaries once `init_gic` ran.
pub fn init_gic_cpu() -> Result<(), &'static str> {
    match version() {
        Some(GicVersion::V3) => super::cpu::init_gic_cpu(),
        Some(GicVersion::V2) => v2::init_cpu(dist_base(), cpu_base()),
        None => Err("GIC not brought up on the boot CPU"),
    }
}

/// The GIC `init_gic` chose, once it has. The CPU interface of a GICv3 is system
/// registers in the core, which a core that powers down loses.
pub fn chosen_version() -> Option<GicVersion> {
    version()
}
