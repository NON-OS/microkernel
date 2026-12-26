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

//! Whether the bytes at the FADT's FIRMWARE_CTRL are a FACS whose Global
//! Lock may be touched: its signature, a length that holds the fixed part
//! (ACPI 6.5, 5.2.10, 64 bytes) and the 64-byte alignment the table must
//! have, which keeps the lock word aligned. Pure: the host proofs mount
//! this file as it is.

/// The FACS's fixed part; the Global Lock word lies inside it.
pub(crate) const FACS_LEN: u32 = 64;
/// The Global Lock's offset in the FACS (table 5.14).
pub(crate) const LOCK_AT: u64 = 16;
const ALIGN: u64 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    Unmapped,
    Unaligned,
    Signature,
    Length,
}

/// `head` is the first eight bytes at `phys`, the signature and length,
/// or None when they are not mapped.
pub(crate) fn facs_head(phys: u64, head: Option<[u8; 8]>) -> Result<(), Refused> {
    let Some(h) = head else { return Err(Refused::Unmapped) };
    if !phys.is_multiple_of(ALIGN) {
        return Err(Refused::Unaligned);
    }
    if h[..4] != *b"FACS" {
        return Err(Refused::Signature);
    }
    if u32::from_le_bytes([h[4], h[5], h[6], h[7]]) < FACS_LEN {
        return Err(Refused::Length);
    }
    Ok(())
}

/// What the boot says of a FACS whose lock it leaves alone.
pub(crate) fn why(r: Refused) -> &'static str {
    match r {
        Refused::Unmapped => "it is not mapped",
        Refused::Unaligned => "it does not start on a 64-byte boundary",
        Refused::Signature => "the bytes there carry another name",
        Refused::Length => "it is shorter than the 64 bytes it must hold",
    }
}
