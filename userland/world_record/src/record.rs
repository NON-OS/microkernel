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

//! A decoded record: its publisher, its seq and expiry, and its body.

use alloc::string::String;
use alloc::vec::Vec;

use crate::layout::{MACHINE_ID, MLDSA65_PUB, NYM_ADDRESS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Hello = 1,
    Listing = 2,
    Tombstone = 3,
}

/// The keys a publisher signs with; the ed25519 key is the one its listing
/// ids are derived from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Publisher {
    pub ed25519: [u8; 32],
    pub mldsa65: [u8; MLDSA65_PUB],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// A publisher machine and the Nym address it is reached at.
    Hello { machine_id: [u8; MACHINE_ID], nym: [u8; NYM_ADDRESS] },
    /// A published program: the listing bytes of the marketplace and the
    /// the receipt of build, kept as they are, and the shape of the building.
    Listing {
        machine_id: [u8; MACHINE_ID],
        app_id: String,
        listing_id: [u8; 32],
        release: Vec<u8>,
        receipt: Vec<u8>,
        shape: Vec<u8>,
    },
    /// A listing withdrawn by its publisher; its app id is carried so the
    /// listing id is checked against the key of the publisher, as a listing is.
    Tombstone { app_id: String, listing_id: [u8; 32] },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub publisher: Publisher,
    pub seq: u64,
    pub expiry_ms: u64,
    pub body: Body,
}

impl Record {
    pub fn kind(&self) -> Kind {
        match self.body {
            Body::Hello { .. } => Kind::Hello,
            Body::Listing { .. } => Kind::Listing,
            Body::Tombstone { .. } => Kind::Tombstone,
        }
    }
}
