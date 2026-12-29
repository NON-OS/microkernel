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

#[path = "../../../../../src/hardware/block_device/error.rs"]
mod error;
// The clock of the give-up line.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/wait_since.rs"]
mod wait_since;
// The endpoint pass, extracted and no longer built into the kernel.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/pass.rs"]
mod pass;
// Which driver groups the boot disk walk passes over.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/boot_class.rs"]
mod boot_class;
// What one disk asked for the boot disk comes to.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/boot_row_rule.rs"]
mod boot_row_rule;
// The walk for the boot disk over its groups.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/boot_walk_rule.rs"]
mod boot_walk_rule;
// One driver end in one word.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/end_word.rs"]
mod end_word;
// The boot disk verdict and what follows from it.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/verdict.rs"]
mod verdict;
// The boot disk state record the desktop reads.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/disk_record.rs"]
mod disk_record;
// Whether the boot disk starts as the loader copy of the store does.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/head_verdict.rs"]
mod head_verdict;
// Which rows the pass of the toolchain list asks.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/boot_rule.rs"]
mod boot_rule;
// How many disk lines a boot says.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/said_rule.rs"]
mod said_rule;
// Which refusals are of the caller.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/refusal.rs"]
mod refusal;
// What a pass's end does with a NONOS disk that is not the boot disk.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/other_disk.rs"]
mod other_disk;

pub use error::BlockDeviceError;

#[cfg(test)]
mod boot_class_tests;
#[cfg(test)]
mod boot_early_tests;
#[cfg(test)]
mod boot_groups_tests;
#[cfg(test)]
mod boot_inputs_tests;
#[cfg(test)]
mod boot_keep_tests;
#[cfg(test)]
mod boot_row_rule_tests;
#[cfg(test)]
mod boot_rule_tests;
#[cfg(test)]
mod boot_walk_rule_tests;
#[cfg(test)]
mod boot_walk_tests;
#[cfg(test)]
mod caller_wait_tests;
#[cfg(test)]
mod disk_sites_tests;
#[cfg(test)]
mod disk_state_tests;
#[cfg(test)]
mod end_word_tests;
#[cfg(test)]
mod gave_up_tests;
#[cfg(test)]
mod head_verdict_tests;
#[cfg(test)]
mod other_disk_tests;
#[cfg(test)]
mod other_disk_usb_tests;
#[cfg(test)]
mod pass_tests;
#[cfg(test)]
mod said_rule_tests;
#[cfg(test)]
mod wait_since_tests;
// Who the block clients serve: a driver, the store's holder, or the data
// volume's own I/O.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/probe_rule.rs"]
mod probe_rule;
#[cfg(test)]
mod probe_tests;
// Which disk group a program of the inventory stands for, and the census
// counting a controller its driver found empty.
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/program_rule.rs"]
mod program_rule;
#[cfg(test)]
mod served_empty_tests;
#[cfg(test)]
mod verdict_tests;
#[cfg(test)]
mod volume_gate_glue;
#[cfg(test)]
mod volume_gate_openers;
#[cfg(test)]
mod volume_gate_tests;
#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/volume_rule.rs"]
mod volume_rule;
