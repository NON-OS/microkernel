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

//! A hardware receipt, version 1: a machine hardware report and the
//! NONOSATT document its TPM signed over the challenge of the report.
//!
//! ```text
//! "NONOS-HWRECEIPT\n" (16 bytes)
//! version  u16 = 1
//! reserved u16 = 0
//! report   u32 length, then the report (nonos_hwreport, version 1)
//! quote    u32 length, then the NONOSATT document
//! ```
//!
//! Integers are little-endian, as in the rest of the ABI. The challenge the
//! document was made with is BLAKE3 over the domain and the bytes of the report,
//! so the signature of the TPM covers every line of the report through the
//! the qualifying data of the document (src/security/attest_doc/binding.rs).

#![no_std]

pub mod bundle;
pub mod challenge;
pub mod digest;

pub use bundle::{read, write, Refused, Sealed};
pub use challenge::challenge;
pub use digest::{digest, SEND_DOMAIN};
