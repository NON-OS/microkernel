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

use uefi::prelude::*;

use crate::display::{draw_boot_progress, log_hash, log_ok};
use crate::display::{update_stage, BootCryptoState, StageStatus, STAGE_BLAKE3_HASH};
use crate::kernel_verify::{verify_kernel_crypto, CryptoVerifyResult};
use crate::security::{audit, set_kernel_measurement, AuditEvent};

use super::super::uefi::TOTAL_BOOT_STAGES;

pub fn compute_hash(
    st: &mut SystemTable<Boot>,
    data: &[u8],
    state: &mut BootCryptoState,
    gop: bool,
) -> CryptoVerifyResult {
    update_stage(STAGE_BLAKE3_HASH, StageStatus::Running);
    draw_boot_progress(5, TOTAL_BOOT_STAGES);
    let result = match verify_kernel_crypto(data, st) {
        Ok(measured) => measured,
        Err(reason) => {
            update_stage(STAGE_BLAKE3_HASH, StageStatus::Failed);
            if gop {
                crate::display::show_error_screen(reason.as_bytes());
            }
            crate::boot::util::fatal_reset(st, reason);
        }
    };
    set_kernel_measurement(result.kernel_hash_full);
    audit(AuditEvent::HashComputed, 0, b"kernel hash");
    state.kernel_hash.copy_from_slice(&result.kernel_hash_full);
    let hash = crate::display::text::Text::new().hex(&result.kernel_hash_full);
    crate::display::boot::ledger::live::note(crate::display::boot::ledger::MEASURE, hash);
    update_stage(STAGE_BLAKE3_HASH, StageStatus::Success);
    draw_boot_progress(6, TOTAL_BOOT_STAGES);
    if gop {
        log_ok(b"BLAKE3-256 hash computed");
        log_hash(b"BLAKE3 ", &result.kernel_hash_full);
    }
    result
}
