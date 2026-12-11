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

//! HMAC-based constructions: HMAC-SHA-256/512, HKDF, HOTP and TOTP,
//! PBKDF2-HMAC-SHA-512 and the streaming `HmacSha256`.

mod core;
mod hkdf;
mod otp;
mod pbkdf2;
mod streaming;

pub use self::core::{hmac_sha256, hmac_sha512, hmac_verify};
pub use hkdf::{hkdf, hkdf_expand, hkdf_extract};
pub use otp::{hotp_hmac_sha256, totp_hmac_sha256};
pub use pbkdf2::pbkdf2_hmac_sha512;
pub use streaming::HmacSha256;
