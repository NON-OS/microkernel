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

//! The read of a publish document, field by field, to its last byte.

use super::consts::{MAX_PUB, PUB_MAGIC, PUB_VERSION};
use crate::consts::{AK_LEN, MAX_ATTEST, MAX_SIG};
use crate::read::Be;
use crate::{FormatFault, Refusal};

/// A publish document as it was read; every slice borrows the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Publish<'a> {
    /// L6 of the receipt this document sits in.
    pub head: &'a [u8; 32],
    /// The Ed25519 developer key of the app.
    pub app_key: &'a [u8; 32],
    pub pcr8: &'a [u8; 32],
    pub pcr9: &'a [u8; 32],
    /// The `TPMS_ATTEST` the TPM signed.
    pub attest: &'a [u8],
    /// The `TPMT_SIGNATURE` over it.
    pub signature: &'a [u8],
    /// The point of the publish key, x then y.
    pub ak_public: &'a [u8; AK_LEN],
}

impl<'a> Publish<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Refusal> {
        if bytes.len() > MAX_PUB {
            return Err(Refusal::Format(FormatFault::Oversize));
        }
        let mut r = Be::new(bytes);
        if r.array::<8>().map_err(Refusal::Format)? != PUB_MAGIC {
            return Err(Refusal::Format(FormatFault::Magic));
        }
        match r.u32().map_err(Refusal::Format)? {
            PUB_VERSION => body(r).map_err(Refusal::Format),
            other => Err(Refusal::Version(other)),
        }
    }
}

fn body(mut r: Be<'_>) -> Result<Publish<'_>, FormatFault> {
    let head = r.array()?;
    let app_key = r.array()?;
    let pcr8 = r.array()?;
    let pcr9 = r.array()?;
    let attest = r.sized(true, 1, MAX_ATTEST)?;
    let signature = r.sized(true, 1, MAX_SIG)?;
    let ak_public = r.sized(true, AK_LEN, AK_LEN)?.try_into().map_err(|_| FormatFault::Value)?;
    r.finish()?;
    Ok(Publish { head, app_key, pcr8, pcr9, attest, signature, ak_public })
}
