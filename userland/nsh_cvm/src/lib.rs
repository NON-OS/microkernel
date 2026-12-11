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

//! The nsh/1 client check of the hardware evidence of a confidential VM
//! (docs/nsh/nsh-v1-cvm.md, docs/nsh/nsh-v1-cvm-tdx.md): an AMD SEV-SNP
//! report (`snp`) or an Intel TDX quote (`tdx`), signed under the CPU
//! vendor root, so the client relies on the vendor and not on the hosting
//! provider. Each check refuses with its own name and the first refusal
//! ends it.

#![no_std]

extern crate alloc;

pub mod der;
pub mod json;
pub mod snp;
pub mod tdx;
pub mod x509;
