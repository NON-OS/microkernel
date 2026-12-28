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

use super::constants::flags;
use super::system::Module;

/*
 * What the loader leaves for an install: the loader image and the kernel
 * image file it verified (the two regions an installer writes to a disk),
 * the partition the loader was read from (so the installer can leave that
 * disk out), and whether the person chose "Install NONOS" in the boot menu. The
 * regions reach the kernel as the handoff's module table, the request as
 * `flags::INSTALL_REQUESTED` in the handoff's flags. The boot profile the
 * menu resolved to rides beside it as its `flags::PROFILE_*` bit. The boot
 * evidence the kernel checks this loader with rides in the same module table:
 * the TCG log, the loader's trailer and the boot-root record. So does the
 * package store, read whole through the firmware's disk driver, and the
 * live plan's model files when the machine has the memory for them, and the
 * firmware package's files (`entry/firmware_package.rs`), and the rollback
 * index this boot accepted (`rollback.rs`), and the floor's approvals
 * (`floor_approval.rs`), and the kernel setup choices (`setup.rs`).
 */
#[derive(Copy, Clone, Default)]
pub struct InstallHandoff {
    pub source: [Module; 3],
    pub evidence: [Module; 3],
    pub store: Module,
    pub mirror: Module,
    pub firmware: [Module; 8],
    /* The package's licence, for an installed disk (firmware_package.rs). */
    pub firmware_licence: Module,
    /* The rollback index this boot accepted (rollback.rs). */
    pub rollback: Module,
    /* The release's approvals of the floor's writes, for an installed disk
     * (floor_approval.rs). */
    pub floor_approval: Module,
    /* The kernel setup choices (setup.rs). */
    pub setup: Module,
    /* The DMA consent of this boot (flags::DMA_CONSENT). */
    pub dma_consent: bool,
    pub requested: bool,
    pub profile: u64,
}

impl InstallHandoff {
    /* Every region the kernel is left. */
    pub fn regions_mut(&mut self) -> impl Iterator<Item = &mut Module> {
        self.source
            .iter_mut()
            .chain(self.evidence.iter_mut())
            .chain([
                &mut self.store,
                &mut self.mirror,
                &mut self.rollback,
                &mut self.floor_approval,
            ])
            .chain(self.firmware.iter_mut())
            .chain([&mut self.firmware_licence])
    }

    /* The handoff flag bits the menu's choice sets, or none. */
    pub const fn handoff_flag(&self) -> u64 {
        let install = if self.requested { flags::INSTALL_REQUESTED } else { 0 };
        install | self.profile
    }
}
