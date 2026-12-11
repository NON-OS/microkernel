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

use super::error::ImageValidationError;
use super::signature::validate_signature_size;
use crate::image_format::parse::{parse_image_footer, ParsedImage};
use crate::image_format::types::{HashAlgorithm, SignatureAlgorithm};

pub const MIN_KERNEL_SIZE: usize = 64;
pub const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

pub fn validate_image(data: &[u8]) -> Result<ParsedImage<'_>, ImageValidationError> {
    let parsed = parse_image_footer(data)?;

    validate_kernel_payload(&parsed)?;
    validate_signature_size(parsed.signature_bytes, parsed.signature_algorithm)?;
    validate_proof_if_present(&parsed)?;
    validate_algorithm_consistency(&parsed)?;

    Ok(parsed)
}

fn validate_kernel_payload(parsed: &ParsedImage<'_>) -> Result<(), ImageValidationError> {
    if parsed.kernel_bytes.len() < MIN_KERNEL_SIZE {
        return Err(ImageValidationError::KernelTooSmall);
    }

    if !parsed.kernel_bytes.starts_with(&ELF_MAGIC) {
        return Err(ImageValidationError::KernelNotElf);
    }

    Ok(())
}

fn validate_proof_if_present(parsed: &ParsedImage<'_>) -> Result<(), ImageValidationError> {
    if let Some(proof_bytes) = parsed.proof_bytes {
        /*
         * A shape check only; kernel_verify checks the trailer itself. The
         * magic comes from the path crate, never a copy of it.
         */
        let stark = proof_bytes.starts_with(&nonos_attest_path::MAGIC_V4);
        let native = proof_bytes.starts_with(&nonos_attest_path::MAGIC_V5);
        if native && !cfg!(feature = "dev-attest") {
            return Err(ImageValidationError::ProofRequired);
        }
        let path_only =
            cfg!(feature = "dev-attest") && proof_bytes.starts_with(&nonos_attest_path::MAGIC);
        if !stark && !native && !path_only {
            return Err(ImageValidationError::ProofMagicInvalid);
        }
    }

    Ok(())
}

fn validate_algorithm_consistency(parsed: &ParsedImage<'_>) -> Result<(), ImageValidationError> {
    if parsed.hash_algorithm != HashAlgorithm::Blake3_256 {
        return Err(ImageValidationError::HashAlgorithmMismatch);
    }
    if parsed.signature_algorithm != SignatureAlgorithm::Ed25519MlDsa65 {
        return Err(ImageValidationError::SignatureAlgorithmMismatch);
    }

    Ok(())
}
