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

use crate::log::logger::{log_debug, log_info};
use crate::security::check::measured_rule::{measured, Tcg2State};
use crate::security::tpm_extend::active::tcg2_state;
use crate::security::{extend_pcr_measurement, PCR_BOOTLOADER};
use uefi::prelude::*;

/// Measured boot is active only as measured_rule.rs says: the probe went in,
/// SHA-256 is an active bank and a crypto-agile event log is kept. A TPM that
/// only answers the probe no longer reads as ACTIVE (NKA-2026-068).
pub fn check_measured_boot(st: &mut SystemTable<Boot>) -> bool {
    let test_data = b"NONOS:TPM:PROBE:v1";
    if !extend_pcr_measurement(st, PCR_BOOTLOADER, test_data) {
        log_debug("security", "TPM 2.0 not available");
        return false;
    }
    let none = Tcg2State { banks: None, agile_log: false };
    let state = tcg2_state(st.boot_services()).unwrap_or(none);
    if measured(true, &state) {
        log_info("security", "TPM 2.0 measured boot active: SHA-256 bank and event log");
        return true;
    }
    log_info("security", "TPM 2.0 answers, but no SHA-256 bank or event log: not measuring");
    false
}
