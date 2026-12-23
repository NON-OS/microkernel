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

//! What a person chose, in the TPM before the kernel runs: PCR 12, with its
//! own entry in the event log of the firmware. It is extended on every boot
//! with a TPM, defaults included, so a PCR 12 at zero never passes for one
//! that was measured.
//!
//! Not PCR 8. That one is the same on every machine of a release, and a
//! checker compares it with the value the release publishes
//! (userland/nsh_attest); a choice of one person in it would fail them all.
//! Nothing the kernel seals binds PCR 12, so no key it holds moves with a
//! setting. The seal on the saved settings does bind it, at zero, which is
//! why this runs after the save and before the hand-off.
//!
//!   PCR12 = SHA-256(0^32 || SHA-256(SHA-256(domain || record || dma)))

use uefi::prelude::*;

use super::choose::Chosen;
use crate::handoff::types::setup::SETUP_LEN;
use crate::log::logger::log_warn;
use crate::security::{extend_pcr_measurement, tpm_present, PCR_SETUP};

const DOMAIN: &[u8; 22] = b"NONOS:SETUP:CONFIG:v1\0";

/// Extend PCR 12 with the record the kernel is handed and the DMA setting,
/// the one choice that reaches it by a flag. Once a boot.
pub fn measure(st: &mut SystemTable<Boot>, chosen: &Chosen) {
    if !tpm_present(st.boot_services()) {
        return;
    }
    let mut config = [0u8; DOMAIN.len() + SETUP_LEN + 1];
    config[..DOMAIN.len()].copy_from_slice(DOMAIN);
    config[DOMAIN.len()..DOMAIN.len() + SETUP_LEN].copy_from_slice(&chosen.record());
    config[DOMAIN.len() + SETUP_LEN] = crate::boot_entry::dma_consent(st.runtime_services()) as u8;
    if !extend_pcr_measurement(st, PCR_SETUP, &config) {
        log_warn("setup", "the TPM did not take the measurement of the settings");
    }
}
