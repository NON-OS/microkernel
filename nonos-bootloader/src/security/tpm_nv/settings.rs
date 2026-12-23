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
//! the self-test defines, and the mark that something was saved
//! (settings_mark.rs). The rollback floor is read here for the screen,
//! and only read.

use super::approvals::Approvals;
use super::increment::nv_increment;
use super::pair::BOOT;
use super::pair_state::{pair_state_with, PairState};
use super::policy_key::release_policy;
use super::read::nv_read_counter;
use super::selftest::tpm_counter_selftest;
use super::settings_lock::{close, Lock};
use super::settings_mac::settings_mac;
use super::settings_mark::{prepare, set, Mark};
use crate::security::tpm_extend::submit_tpm_command;
use uefi::table::boot::BootServices;

pub fn seal_settings(bs: &BootServices, data: &[u8]) -> Option<[u8; 32]> {
    let mut submit = |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok();
    settings_mac(&mut submit, data)
}

/// Close the lock on the seal with `digest`, unless it is closed.
pub fn close_settings(bs: &BootServices, digest: &[u8; 32]) -> Lock {
    close(&mut |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok(), digest)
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

/// How the mark of a save stands, defined here when the TPM lets it.
pub fn saved_mark(bs: &BootServices) -> Mark {
    prepare(&mut |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok())
}

/// Set the mark; whether it stands.
pub fn mark_saved(bs: &BootServices) -> bool {
    set(&mut |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok())
}

/// The rollback floor pair as it stands; None when this loader holds no
/// release key to know it by.
pub fn floor_state(bs: &BootServices) -> Option<PairState> {
    let key = release_policy(Approvals::NONE)?.key_name();
    let submit = |cmd: &[u8], resp: &mut [u8]| submit_tpm_command(bs, cmd, resp).ok();
    Some(pair_state_with(submit, &key, BOOT))
}

/// Whether the TPM keeps a floor, without which Hardened and Air-Gapped stop.
pub fn floor_kept(bs: &BootServices) -> bool {
    matches!(floor_state(bs), Some(PairState::Kept(_)))
}
