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

//! The commands:
//!
//! - `keygen --out DIR`: a new fleet authority key, `authority.secret`
//!   (mode 0600) and `authority.public`, and its key id.
//! - `challenge --host-keys F`: a fresh nonce, and the challenge the
//!   the document of the machine must answer for those keys.
//! - `body --expect F --answer F --doc F --nonce HEX --host-keys F --host NAME
//!   --fleet HEX --loader HEX [--loader HEX ...] [--boot-app HEX ...]
//!   --days N --authority F --out F`: the unsigned certificate body, shown,
//!   and its SHA-256.
//! - `sign --body F --expect HEX --key F --out F`: the signed certificate,
//!   checked and shown before it is written.
//! - `show --cert F --authority F`: a checked certificate, field by field.
//! - `inspect --doc F | --serial F [--challenge HEX]`: the document of a machine,
//!   checked as far as it can be without an enrolment, and described.
//! - `client-policy --key F --fleet HEX --serial N --authority F
//!   [--authority F ...] --releases F [--revoked F ...]
//!   [--host NAME=ADDR[,ADDR...]@PORT ...] --out F`: the signed
//!   `nsh-client-policy/1` file, opened as a client would before it is
//!   written.
//!
//! - `credential --ek-public F --ek-cert F [--ek-ca F ...] --ak-public F
//!   --out DIR`: the EK checked to a pinned TPM vendor root, and a
//!   credential made to it for that AK.
//! - `activated --expect F --answer F`: the AK, once the machine answered
//!   with the credential.
//!
//! No command overwrites a file, so a key or a certificate is never lost
//! to a mistyped path.

mod args;
mod challenge;
mod client_policy;
mod credential;
mod files_pin;
mod inspect;
mod keygen;
mod make;
mod policy_read;
mod sign;

mod dispatch;

pub use dispatch::run;
