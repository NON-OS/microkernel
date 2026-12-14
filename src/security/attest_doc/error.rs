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

use crate::security::tpm::error::TpmError;
use crate::security::tpm::machine_key::KeyError;
use crate::security::tpm::quote::QuoteError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttestDocError {
    /// A running capsule went unrecorded at some point, so the machine can no
    /// longer describe itself completely and refuses to try.
    RegistryIncomplete,
    Tpm(TpmError),
    /// The publish key could not be made or flushed (ADR 0003).
    Key(KeyError),
    Quote(QuoteError),
    /// The quoted PCRs could not be read.
    PcrRead,
    /// Twice, a PCR moved between its read and the quote.
    PcrsMoved,
    /// The loader's event log is longer than a document carries.
    LogTooLarge,
    /// A PCR 14 extend failed, so the log no longer describes the PCR.
    MeasureFailed,
}

impl AttestDocError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RegistryIncomplete => "attestation registry incomplete",
            Self::Tpm(e) => e.as_str(),
            Self::Key(e) => e.as_str(),
            Self::Quote(e) => e.as_str(),
            Self::PcrRead => "the quoted pcrs could not be read",
            Self::PcrsMoved => "a pcr moved between its read and the quote, twice",
            Self::LogTooLarge => "the tcg event log is too large for the document",
            Self::MeasureFailed => "a pcr 14 extend failed; the log no longer matches",
        }
    }
}
