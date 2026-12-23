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

use super::{
    delay::mini_delay,
    display_status::{print_kernel_size, print_verification_failure, print_verification_success},
    footer::handle_missing_footer,
    helpers::{
        compute_and_display_hash, initialize_crypto_if_needed, measurement_ready,
        verify_and_display_signature,
    },
    trailer::verify_kernel_self_attestation,
    types::CryptoVerifyResult,
};
use crate::display::boot::ledger::{live, MEASURE, PROOF, SIGNATURE};
use crate::display::{text::Text, StageStatus};
use crate::image_format::{has_production_footer, validate_image};
use crate::log::logger::{log_error, log_info};
use uefi::prelude::*;

pub fn verify_kernel_crypto(
    kernel_data: &[u8],
    st: &mut SystemTable<Boot>,
) -> Result<CryptoVerifyResult, &'static str> {
    log_info("kernel_verify", "Starting cryptographic verification");
    measurement_ready(initialize_crypto_if_needed(st), kernel_data.len())?;
    let mut result = CryptoVerifyResult::new();
    if !has_production_footer(kernel_data) {
        handle_missing_footer(kernel_data, &mut result, st);
        return Ok(result);
    }
    let parsed = match validate_image(kernel_data) {
        Ok(p) => p,
        Err(e) => {
            log_error("kernel_verify", "Image validation failed");
            log_error("kernel_verify", e.as_str());
            compute_and_display_hash(kernel_data, &mut result, st);
            return Ok(result);
        }
    };
    result.kernel_code_size = parsed.kernel_bytes.len();
    result.signature_present = true;
    print_kernel_size(st, parsed.kernel_bytes.len());
    mini_delay();
    compute_and_display_hash(parsed.kernel_bytes, &mut result, st);
    let kernel_hash = result.kernel_hash_full;
    live::note(MEASURE, Text::new().hex(&kernel_hash));
    live::event(MEASURE, StageStatus::Success);
    live::event(SIGNATURE, StageStatus::Running);
    verify_and_display_signature(
        &kernel_hash,
        parsed.footer.rollback_index,
        parsed.signature_algorithm,
        parsed.signature_bytes,
        &mut result,
        st,
    );
    if result.signature_valid {
        live::event(SIGNATURE, StageStatus::Success);
        print_verification_success(st);
    } else {
        live::done(SIGNATURE);
        print_verification_failure(st);
    }
    live::event(PROOF, StageStatus::Running);
    verify_kernel_self_attestation(&parsed, &mut result);
    if result.kernel_attested() {
        live::note(PROOF, proof_value(&result));
        live::event(PROOF, StageStatus::Success);
    } else {
        live::done(PROOF);
    }
    log_info("kernel_verify", "Cryptographic verification complete");
    Ok(result)
}

/// The root the proof was checked under. A development loader checks the path
/// to that root alone, and says so.
fn proof_value(result: &CryptoVerifyResult) -> Text {
    if cfg!(feature = "dev-attest") {
        return Text::new().push(b"path only, no STARK");
    }
    Text::new().hex(&result.attest_policy().kernel_root)
}
