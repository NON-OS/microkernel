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

//! Whether this boot is a live boot: the disk the block layer chose holds no
//! plan, or a plan whose volume is empty (`Plan::is_live`), or no driver of
//! the kernel's brought up the store the loader read. The machine volume of
//! such a boot is held in RAM. MkTpmOwner's SEAL runs only on such a boot,
//! from the installer.
//!
//! An install boot never opens the machine volume, so the answer cannot
//! wait for it: whoever asks first reads the plan, and the volume's open
//! decides by the same rule (`live_rule.rs`). The first definite answer is
//! kept for the rest of the boot, so a plan sector rewritten later cannot
//! change it; a disk not ready yet decides nothing and is asked again.

use super::error::VolumeError;
use super::live_rule::{live_rule, Latch, PlanRead};
use super::plan_read::read_plan;
use super::plan_types::{Plan, PlanError};
use crate::hardware::block_device::BlockDeviceError;

static ANSWER: Latch = Latch::new();

fn classify(read: &Result<Plan, VolumeError>) -> PlanRead {
    match read {
        Ok(plan) => PlanRead::Plan { empty_volume: plan.is_live() },
        Err(VolumeError::Plan(PlanError::NoPlan)) => PlanRead::NoPlan,
        Err(VolumeError::Device(BlockDeviceError::Dead))
            if crate::hardware::block_device::store_copy::present() =>
        {
            PlanRead::DeadWithStoreCopy
        }
        Err(_) => PlanRead::Unknown,
    }
}

/// Keep the answer a plan read gave, if it gave one.
pub(super) fn decide(read: &Result<Plan, VolumeError>) {
    ANSWER.decide(live_rule(classify(read)));
}

/// Whether this boot is a live boot.
pub fn live() -> bool {
    if ANSWER.get().is_none() {
        decide(&read_plan());
    }
    ANSWER.get() == Some(true)
}
