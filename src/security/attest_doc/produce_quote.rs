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

//! The PCRs read and quoted together. The values are read first, then
//! quoted, then the digest of the quote is checked against them: a value the
//! document carries is one the TPM signed. A PCR extended between the read
//! and the quote moves the digest; the pair is taken once more, and a
//! second disagreement is refused rather than handed out.

use alloc::vec::Vec;

use super::error::AttestDocError;
use super::produce_judge::judge;
use super::quote_shape::RESPONSE_MAX;
use crate::security::tpm::boot_reads::read_pcrs;
use crate::security::tpm::error::TpmError;
use crate::security::tpm::quote::build_quote;
use crate::security::tpm::transact_resending;

const TRIES: usize = 2;

pub(super) struct Quoted<const N: usize> {
    pub pcrs: [[u8; 32]; N],
    pub attest: Vec<u8>,
    pub signature: Vec<u8>,
}

/// The PCRs of `list` read and quoted by the key `ak`.
pub(super) fn quote_pcrs<const N: usize>(
    ak: u32,
    qualifying: &[u8],
    list: &[u8; N],
) -> Result<Quoted<N>, AttestDocError> {
    let read = || read_pcrs(list).map_err(|_| AttestDocError::PcrRead);
    let cmd = build_quote(ak, qualifying, list);
    // SAFETY: a quote reads PCR state and signs it. It
    // creates no objects and changes no key material.
    let quote = |buf: &mut [u8]| unsafe { transact_resending(&cmd, buf) };
    quote_with(qualifying, list, read, |buf| quote(buf).map_err(AttestDocError::Tpm))
}

/// The same over any read and quote: those of the TPM, or those of a test.
pub(super) fn quote_with<const N: usize>(
    qualifying: &[u8],
    list: &[u8; N],
    mut read: impl FnMut() -> Result<[[u8; 32]; N], AttestDocError>,
    mut quote: impl FnMut(&mut [u8]) -> Result<usize, AttestDocError>,
) -> Result<Quoted<N>, AttestDocError> {
    let mut buf = [0u8; RESPONSE_MAX];
    for _ in 0..TRIES {
        let pcrs = read()?;
        let len = quote(&mut buf)?;
        if let Some(q) = judge(
            qualifying,
            list,
            pcrs,
            buf.get(..len).ok_or(AttestDocError::Tpm(TpmError::InvalidResponse))?,
        )? {
            return Ok(q);
        }
    }
    Err(AttestDocError::PcrsMoved)
}
