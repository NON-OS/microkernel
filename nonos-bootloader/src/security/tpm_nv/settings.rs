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

//! The TPM behind saved kernel setup, over the TCG2 protocol of the
//! firmware: its seal (settings_mac.rs) and its save counter, the NV counter
//! the self-test defines.

use super::increment::nv_increment;
use super::read::nv_read_counter;
use super::selftest::tpm_counter_selftest;
use super::settings_mac::settings_mac;
use crate::security::tpm_extend::submit_tpm_command;
use uefi::table::boot::BootServices;

pub fn seal_settings(bs: &BootServices, data: &[u8]) -> Option<[u8; 32]> {
    let mut submit = |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok();
    settings_mac(&mut submit, data)
}

pub fn save_counter(bs: &BootServices) -> Option<u64> {
    nv_read_counter(bs).ok()
}

/// The counter a save starts from, defined when the TPM has none.
pub fn begin_saves(bs: &BootServices) -> Option<u64> {
    tpm_counter_selftest(bs).ok()
}

/// Count one save; the counter after it.
pub fn count_save(bs: &BootServices) -> Option<u64> {
    nv_increment(bs).ok()?;
    nv_read_counter(bs).ok()
}
