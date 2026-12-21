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

//! BIP-GMAC-256, the integrity check on protected group management
//! frames: the key, the MIC, the MME element, protecting a frame and
//! verifying one.

pub mod error;
pub mod key;
pub mod mic;
pub mod mmie;
pub mod protect;
pub mod verify;

pub use error::BipError;
pub use key::BipGmacKey;
pub use mic::{ipn_octets, FC1_MASK};
pub use mmie::{ELEMENT_ID, IPN_MAX, MIC_LEN, MMIE_LEN};
pub use protect::protect;
pub use verify::verify;
