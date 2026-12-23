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

//! How much AML a DSDT or SSDT declares after its header, or why none is
//! read: a length under the header, none past it, or past any real table.
//! Pure: the host proofs mount this file as it is.

/// The SDT header before every AML block.
pub(crate) const HEADER: usize = 36;
/// Real DSDT and SSDT tables are tens to low hundreds of kilobytes; a
/// length past this is a corrupt field, not a table.
pub(crate) const MAX_AML_LEN: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    Short,
    Empty,
    TooLong,
}

/// The bytes of AML after the header of a table declared `declared` long.
pub(crate) fn aml_len(declared: u32) -> Result<usize, Refused> {
    let total = declared as usize;
    if total < HEADER {
        Err(Refused::Short)
    } else if total > MAX_AML_LEN {
        Err(Refused::TooLong)
    } else if total == HEADER {
        Err(Refused::Empty)
    } else {
        Ok(total - HEADER)
    }
}

/// What the boot says of a block it does not read.
pub(crate) fn why(r: Refused) -> &'static str {
    match r {
        Refused::Short => "it says it is shorter than its own header",
        Refused::Empty => "no firmware code after its header",
        Refused::TooLong => "it says it is over 2 MiB, more than any real table",
    }
}
