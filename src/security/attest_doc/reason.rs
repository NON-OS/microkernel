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

//! Why the last attestation was refused, as one byte for MkBootFacts. The
//! byte keeps only the class of refusal, the same class the console line
//! names, and is cleared when a document is made, so it always describes
//! the last attempt: 0 when that one made a document, 9 before any.

use super::error::AttestDocError;
use crate::security::tpm::error::TpmError;
use core::sync::atomic::{AtomicU8, Ordering};

pub const REASON_NONE: u8 = 0;
pub const REASON_NO_TPM: u8 = 1;
pub const REASON_REGISTRY: u8 = 2;
pub const REASON_TPM: u8 = 3;
pub const REASON_KEY: u8 = 4;
pub const REASON_QUOTE: u8 = 5;
pub const REASON_PCRS: u8 = 6;
pub const REASON_LOG: u8 = 7;
pub const REASON_EXTEND: u8 = 8;
pub const REASON_NOT_TRIED: u8 = 9;

pub const fn code(e: AttestDocError) -> u8 {
    match e {
        AttestDocError::Tpm(TpmError::NotPresent) => REASON_NO_TPM,
        AttestDocError::RegistryIncomplete => REASON_REGISTRY,
        AttestDocError::Tpm(_) => REASON_TPM,
        AttestDocError::Key(_) => REASON_KEY,
        AttestDocError::Quote(_) => REASON_QUOTE,
        AttestDocError::PcrRead | AttestDocError::PcrsMoved => REASON_PCRS,
        AttestDocError::LogTooLarge => REASON_LOG,
        AttestDocError::MeasureFailed => REASON_EXTEND,
    }
}

static LAST: AtomicU8 = AtomicU8::new(REASON_NOT_TRIED);

/// Record how an attempt ended.
pub fn note<T>(outcome: &Result<T, AttestDocError>) {
    let reason = match outcome {
        Ok(_) => REASON_NONE,
        Err(e) => code(*e),
    };
    LAST.store(reason, Ordering::Relaxed);
}

pub fn last() -> u8 {
    LAST.load(Ordering::Relaxed)
}
