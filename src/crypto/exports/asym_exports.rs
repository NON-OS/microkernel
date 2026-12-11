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

//! Re-exports the Ed25519 sign and verify API and the Curve25519,
//! Ed25519, P-256 and RSA modules.

pub use super::super::asymmetric::ed25519::{
    sign, verify, verify as verify_ed25519, KeyPair, Signature,
};
pub use super::super::asymmetric::{curve25519, ed25519, p256, rsa};
