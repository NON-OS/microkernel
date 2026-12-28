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

//! Host-runnable proofs for the rollback floor of the bootloader. The real
//! `security::tpm_nv` read and raise sequences and the floor rule are pulled in
//! via `#[path]` and run against a TPM scripted to the specification, so the
//! invariants are proven about the code that gates a kernel boot.

extern crate alloc;

pub mod boot_entry;
pub mod display;
pub mod entropy;
pub mod handoff;
pub mod image_format;
pub mod kernel_verify;
pub mod loader;
pub mod menu;
pub mod paging;
pub mod reloc_bounds;
/// What the system takes once the kernel runs (src/loader/room/need.rs).
#[path = "../../src/loader/room/need.rs"]
pub mod room_need;
pub mod security;
pub mod setup;

/// How a countdown of the loader counts the time (ledger/passed.rs).
#[path = "../../src/display/boot/ledger/passed.rs"]
pub mod ledger_passed;
#[cfg(test)]
mod refusal;
/// The terminal of the boot screens (src/display/tui), the real source.
#[path = "../../src/display/tui/mod.rs"]
pub mod tui;

#[cfg(test)]
mod boot_device_tests;
#[cfg(test)]
mod boot_entry_tests;
#[cfg(test)]
mod bus_masters_tests;
#[cfg(test)]
mod display_mode_tests;
#[cfg(test)]
mod display_order_tests;
#[cfg(test)]
pub mod dma_record_tests;
#[cfg(test)]
mod drive_pair_tests;
#[cfg(test)]
mod entropy_seed_tests;
#[cfg(test)]
mod fb_place_tests;
#[cfg(test)]
mod fb_window_tests;
#[cfg(test)]
mod floor_cmd_tests;
#[cfg(test)]
mod floor_pair_tests;
#[cfg(test)]
mod floor_rule_tests;
#[cfg(test)]
mod floor_shadow_tests;
#[cfg(test)]
mod floor_start_tests;
#[cfg(test)]
mod floor_state_tests;
#[cfg(test)]
mod gpt_entry_tests;
#[cfg(test)]
mod image_format_tests;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod kernel_pcr_tests;
#[cfg(test)]
mod kernel_read_tests;
#[cfg(test)]
mod key_class_tests;
#[cfg(test)]
mod leaving_tests;
#[cfg(test)]
mod measured_rule_tests;
#[cfg(test)]
mod mmap_copy_tests;
#[cfg(test)]
mod mmap_size_tests;
#[cfg(test)]
mod narrow_tests;
#[cfg(test)]
mod pcr4_note_tests;
#[cfg(test)]
mod ph_slot_tests;
#[cfg(test)]
mod pk_rule_tests;
#[cfg(test)]
mod policy_key_tests;
#[cfg(test)]
mod raise_rule_tests;
#[cfg(test)]
mod raise_target_tests;
#[cfg(test)]
mod readable_tests;
#[cfg(test)]
mod reason_tests;
#[cfg(test)]
mod recheck_tests;
#[cfg(test)]
pub mod rollback_record_tests;
#[cfg(test)]
mod room_tests;
#[cfg(test)]
mod scripted_nv;
#[cfg(test)]
mod scripted_policy;
#[cfg(test)]
mod scripted_tpm;
#[cfg(test)]
mod segment_fit_tests;
#[cfg(test)]
mod serial_wait_tests;
#[cfg(test)]
mod setup_tests;
#[cfg(test)]
mod tpm_floor_tests;
#[cfg(test)]
mod tpm_later_tests;
#[cfg(test)]
mod tui_tests;

#[cfg(kani)]
mod kani_proofs;

#[cfg(test)]
mod measurement_tests;
