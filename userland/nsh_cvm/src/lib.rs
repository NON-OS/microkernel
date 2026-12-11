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

//! The nsh/1 client check of the hardware evidence
//! (docs/nsh/nsh-v1-cvm.md). The host NONOSATT document says which
//! confidential computing technology the machine runs under; this crate
//! checks the report of that technology itself, signed by the CPU vendor key, so
//! the client relies on the vendor root and not on the hosting provider.
//! Each check refuses with its own name and the first refusal ends it.

#![no_std]

pub mod der;
pub mod snp;
pub mod x509;
