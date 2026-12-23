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

//! How the boot admits the kernel it is about to jump to.
//!
//! kernel_verify has already folded the kernel self-attestation path against
//! the enrolled boot root and recorded the outcome on the crypto result. Here
//! that outcome becomes the boot attestation. The kernel is measured once no
//! choice can change it any more (kernel_pcr.rs).

use crate::display::{
    draw_boot_progress, show_error_screen, update_stage, StageStatus, STAGE_ZK_VERIFY,
};
use crate::kernel_verify::CryptoVerifyResult;
use crate::log::logger::{log_error, log_info};
use uefi::prelude::*;

use super::result::BootAttestationResult;

/// Attest the loaded kernel and return the verdict carried into the handoff.
pub fn attest_kernel(
    st: &mut SystemTable<Boot>,
    crypto: &CryptoVerifyResult,
) -> BootAttestationResult {
    use crate::boot::uefi::TOTAL_BOOT_STAGES;
    use crate::boot::util::fatal_reset;

    update_stage(STAGE_ZK_VERIFY, StageStatus::Running);
    if crypto.kernel_attested() {
        log_info("attest", "kernel measurement enrolled under the boot root");
        update_stage(STAGE_ZK_VERIFY, StageStatus::Success);
        draw_boot_progress(8, TOTAL_BOOT_STAGES);
        return BootAttestationResult::verified(crypto.kernel_hash_full, crypto.proof);
    }

    /* Every mode, development included: a kernel that is not enrolled does not boot. */
    log_error("attest", "kernel self-attestation missing or invalid");
    update_stage(STAGE_ZK_VERIFY, StageStatus::Failed);
    show_error_screen(b"kernel attestation required");
    fatal_reset(st, "kernel self-attestation missing")
}
