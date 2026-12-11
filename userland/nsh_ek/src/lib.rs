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

//! TPM enrolment for nsh/1, the registrar half (docs/nsh/nsh-v1-ek.md):
//! the EK public area of the EK Credential Profile templates, and
//! TPM2_MakeCredential to it, so a machine proves its attestation key lives
//! in the TPM whose EK the operator checked.

#![no_std]

extern crate alloc;

pub mod chain;
pub mod kdf;
pub mod make;
mod oaep;
pub mod public;

pub use chain::{check_ek, EkRefusal, Root, ROOTS};
pub use make::{make_credential, Credential, MAX_CREDENTIAL};
pub use oaep::oaep_encrypt;
pub use public::EkPublic;
