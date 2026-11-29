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

//! The crypto names the included circuit source expects, from the real sources.

#[path = "../../../capsule_net_anon/src/crypto/compare.rs"]
mod compare;
#[path = "../../../capsule_net_anon/src/crypto/wipe.rs"]
pub mod wipe;

pub use crate::keccak;
pub use crate::sha1;
pub use compare::equal;
#[path = "../../../capsule_net_anon/src/crypto/sha1_once.rs"]
mod sha1_once;
pub use crate::sha256::digest as sha256_software;
pub use nonos_aes::Ctr128Be;
pub use sha1_once::sha1_digest;
