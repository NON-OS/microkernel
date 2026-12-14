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
//! Why a release is refused: one variant for each way each of the five
//! checks fails, in the order they run. A refused release enrols nothing.

use nonos_receipt::Link;
use nonos_receipt_check::Why;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Check 1: BLAKE3-256 of the package is not the package hash.
    Package,
    /// Check 2: BLAKE3-256 of the trailer is not the trailer hash.
    Trailer,
    /// Check 3: Anchor 3 is absent or zero: the release names no receipt.
    NoReceiptNamed,
    /// Check 3: BLAKE3-256 of the receipt is not anchor 3.
    ReceiptHash,
    /// Check 4: A step of the receipt check failed, at this link and field.
    ReceiptStep { link: Link, field: &'static str, why: Why },
    /// Check 4: Every step passed, for another program than the package.
    ReceiptOtherElf,
    /// Check 4: SHA-256 of the trailer is not the trailer digest of link 5.
    ReceiptOtherTrailer,
    /// Check 4: Link 7 is no publish document of the publisher key of the
    /// listing: another key, or a machine document, which names none.
    ReceiptOtherPublisher,
    /// Check 5: The capabilities are not phrases of the table in its order.
    Capabilities,
    /// Check 5: Anchor 2 is absent or zero: the release names no root.
    NoRootNamed,
    /// Check 5: The trailer opens another slot than the app slot.
    NotAppSlot,
    /// Check 5: The trailer does not fold to the root for this program and
    /// exactly these capabilities.
    NoFold,
}

impl Refused {
    /// The check, 1 to 5, that refused.
    pub fn step(&self) -> u8 {
        match self {
            Refused::Package => 1,
            Refused::Trailer => 2,
            Refused::NoReceiptNamed | Refused::ReceiptHash => 3,
            Refused::ReceiptStep { .. }
            | Refused::ReceiptOtherElf
            | Refused::ReceiptOtherTrailer
            | Refused::ReceiptOtherPublisher => 4,
            Refused::Capabilities
            | Refused::NoRootNamed
            | Refused::NotAppSlot
            | Refused::NoFold => 5,
        }
    }
}
