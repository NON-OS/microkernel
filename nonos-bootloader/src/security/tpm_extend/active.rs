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

//! What the TCG2 protocol says of its banks and its event log, for the
//! measured-boot check (check/measured_rule.rs, NKA-2026-068).

use uefi::table::boot::{OpenProtocolAttributes, OpenProtocolParams, SearchType};
use uefi::Identify;

use crate::security::check::measured_rule::Tcg2State;
use crate::security::tpm_types::Tcg2Protocol;

/// EFI_TCG2_EVENT_LOG_FORMAT_TCG_2, the crypto-agile log.
const LOG_FORMAT_TCG_2: u32 = 0x0000_0002;

/// None when there is no TCG2 protocol to ask.
pub fn tcg2_state(bs: &uefi::table::boot::BootServices) -> Option<Tcg2State> {
    let handles = bs.locate_handle_buffer(SearchType::ByProtocol(&Tcg2Protocol::GUID)).ok()?;
    let handle = *handles.first()?;
    // SAFETY: GetProtocol borrows the interface of the TCG2 of the firmware
    // handle, which stays installed while boot services run: the loader
    // starts and disconnects no driver, and the scoped protocol is dropped
    // in this function, before anything could remove it.
    let proto = unsafe {
        bs.open_protocol::<Tcg2Protocol>(
            OpenProtocolParams { handle, agent: bs.image_handle(), controller: None },
            OpenProtocolAttributes::GetProtocol,
        )
    }
    .ok()?;
    let tcg2 = &*proto as *const Tcg2Protocol as *mut Tcg2Protocol;
    let mut banks = 0u32;
    // SAFETY: the protocol is open for this call and writes one u32 here.
    let banks_ok = unsafe { ((*tcg2).get_active_pcr_banks)(tcg2, &mut banks) }.is_success();
    let (mut at, mut last, mut truncated) = (0u64, 0u64, false);
    // SAFETY: as above; the firmware writes the address of the log, the last
    // entry address and whether the log was cut short.
    let log_ok = unsafe {
        ((*tcg2).get_event_log)(tcg2, LOG_FORMAT_TCG_2, &mut at, &mut last, &mut truncated)
    }
    .is_success();
    drop(proto);
    Some(Tcg2State { banks: banks_ok.then_some(banks), agile_log: log_ok && at != 0 })
}
