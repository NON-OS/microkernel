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

//! The time one boot gives its TPM to get ready (tpm_nv/submit.rs).

use core::sync::atomic::{AtomicU32, Ordering};

use uefi::table::boot::BootServices;

use crate::display::boot::ledger::live::waiting;
use crate::log::logger::log_warn;
use crate::security::tpm_nv::submit::{wait_more, SAY_AFTER_MS};

/// What this boot has waited for its TPM, in milliseconds.
static WAITED: AtomicU32 = AtomicU32::new(0);

/// Wait `ms` for the TPM within what one boot gives it, and say so once it is
/// long enough to be seen.
pub fn wait(bs: &BootServices, ms: u32) -> bool {
    let before = WAITED.load(Ordering::Relaxed);
    let Some(total) = wait_more(before, ms) else { return false };
    WAITED.store(total, Ordering::Relaxed);
    if before < SAY_AFTER_MS && total >= SAY_AFTER_MS {
        log_warn("security", "the TPM is not ready yet: waiting for it, 10 s at most");
        waiting(b"waiting for the TPM");
    }
    bs.stall(ms as usize * 1000);
    true
}
