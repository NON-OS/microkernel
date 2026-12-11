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

//! RSA PKCS#1 v1.5 signatures: `DigestInfo` encoding, type 1 padding,
//! signing and SHA-256/384/512 verification.

mod digest;
mod padding;
mod sign;
mod verify;

pub use sign::{sign_message, sign_pkcs1v15};
pub use verify::{
    verify_pkcs1v15, verify_pkcs1v15_sha384, verify_pkcs1v15_sha512, verify_signature,
};
