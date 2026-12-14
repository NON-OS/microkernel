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
//! The five checks of a release, in order, the first that fails refusing
//! it. The package of an app built with `nonos dev` is the bare ELF it
//! wrote to out/NAME, so the ELF digest the receipt is admitted for and the
//! measurement the trailer folds under are both BLAKE3-256 of the package,
//! taken over the whole image as the spawn gate measures it.

use alloc::vec::Vec;

use nonos_hash::sha256;
use nonos_receipt_check::admit;

use crate::fold::folds;
use crate::refused::Refused;
use crate::release::{caps_of, Release, ANCHOR_RECEIPT, ANCHOR_ROOT};

/// What a checked release hands the enrol op and the install record.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Checked {
    /// BLAKE3-256 of the package, the ELF the spawn gate measures.
    pub measurement: [u8; 32],
    /// The capability word the trailer folds under.
    pub caps: u64,
    /// The developer root to enrol.
    pub root: [u8; 32],
    /// The v5 trailer the program is started with.
    pub trailer: Vec<u8>,
    /// The id (L7) of the receipt the install gate admitted.
    pub receipt_id: [u8; 32],
}

fn hash(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}

/// Check `package`, `trailer` and `receipt` against `release`.
pub fn check(
    release: &Release<'_>,
    package: &[u8],
    trailer: &[u8],
    receipt: &[u8],
) -> Result<Checked, Refused> {
    let measurement = hash(package);
    if measurement != release.package_hash {
        return Err(Refused::Package);
    }
    if hash(trailer) != release.zk_trailer_hash {
        return Err(Refused::Trailer);
    }
    let named = release.anchor(ANCHOR_RECEIPT).ok_or(Refused::NoReceiptNamed)?;
    if hash(receipt) != named {
        return Err(Refused::ReceiptHash);
    }
    let admitted = admit(receipt, &measurement).map_err(|r| match r {
        nonos_receipt_check::Refused::Step { link, field, why } => {
            Refused::ReceiptStep { link, field, why }
        }
        nonos_receipt_check::Refused::OtherElf => Refused::ReceiptOtherElf,
    })?;
    if admitted.trailer_digest != sha256(trailer) {
        return Err(Refused::ReceiptOtherTrailer);
    }
    if admitted.publisher != Some(release.publisher) {
        return Err(Refused::ReceiptOtherPublisher);
    }
    let caps = caps_of(release.capabilities).ok_or(Refused::Capabilities)?;
    let root = release.anchor(ANCHOR_ROOT).ok_or(Refused::NoRootNamed)?;
    folds(&measurement, caps, &root, trailer)?;
    let trailer = trailer.to_vec();
    Ok(Checked { measurement, caps, root, trailer, receipt_id: admitted.receipt_id })
}
