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

use super::proof::KernelProof;
use super::types::CryptoVerifyResult;
use crate::log::logger::{log_error, log_info};

pub(super) fn verify_kernel_self_attestation(
    parsed: &crate::image_format::ParsedImage<'_>,
    result: &mut CryptoVerifyResult,
) {
    let Some(trailer) = parsed.proof_bytes else {
        log_info("kernel_verify", "no self-attestation trailer present");
        return;
    };
    result.proof_present = true;
    result.native_path = trailer.starts_with(&nonos_attest_path::MAGIC_V5);
    result.proof_len = super::self_attest::proof_len(trailer);
    #[cfg(feature = "dev-attest")]
    if trailer.starts_with(&nonos_attest_path::MAGIC) {
        if super::self_attest::verify_kernel_path_only(parsed.kernel_bytes, trailer) {
            result.proof = KernelProof::PathOnly;
            log_info(
                "kernel_verify",
                "development kernel: path verified, no STARK proof, never a release",
            );
        } else {
            log_error("kernel_verify", "kernel self-attestation path FAILED");
        }
        return;
    }
    let v4 = trailer.starts_with(&nonos_attest_path::MAGIC_V4);
    if !KernelProof::checks(result.native_path, v4, cfg!(feature = "dev-attest")) {
        let why = if result.native_path {
            "native kernel membership requires a release proof"
        } else {
            "kernel membership trailer format is not recognized"
        };
        log_error("kernel_verify", why);
        return;
    }
    if super::self_attest::verify_kernel_self_attestation(parsed.kernel_bytes, trailer) {
        result.proof = KernelProof::verified(result.native_path);
        let verdict = if result.native_path {
            "development kernel: native path verified, no STARK proof"
        } else {
            "kernel self-attestation path and STARK verified"
        };
        log_info("kernel_verify", verdict);
    } else {
        log_error("kernel_verify", "kernel self-attestation FAILED");
    }
}
