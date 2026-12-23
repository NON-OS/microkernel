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

//! The in-tree Ed25519 signature scheme: field, point and scalar layers,
//! `KeyPair`, `sign`, `verify` and `pubkey_from_secret`.

#![allow(non_snake_case)]
#![allow(clippy::many_single_char_names)]

mod equation;
mod field;
mod generate;
mod point;
mod public;
mod scalar;
mod signature;

pub use public::pubkey_from_secret;
pub use signature::{sign, verify, KeyPair, Signature};

/// The field and point codecs, for the host proofs of their rules.
#[cfg(test)]
pub(crate) use field::{fe_frombytes, fe_tobytes};
#[cfg(test)]
pub(crate) use point::ge_unpack;
