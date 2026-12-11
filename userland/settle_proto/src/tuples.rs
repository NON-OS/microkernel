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

//! The tuples the INTENT kinds write into their call signatures.

/// In a signature, "T" is the OrderTerms tuple and "V" the Voucher
/// tuple, so each table line stays one line.
pub const ORDER_TERMS_TUPLE: &str = "(bytes32,bytes32,bytes32,address,address,uint256,uint64,\
uint64,bytes32,uint64,bytes32,bytes32,bytes32,bytes32)";
pub const VOUCHER_TUPLE: &str =
    "(bytes32,address,address,bytes32,bytes32,uint256,uint64,uint64,bytes32)";
/// The tuples of the work contracts: "L" a Listing, "M" the Statement of a machine,
/// "G" a bond Registration, and "P" below.
pub const LISTING_TUPLE: &str =
    "(uint8,uint8,bytes32,uint256,address,bytes32,bytes32,uint256,bytes32)";
pub const STATEMENT_TUPLE: &str = "(bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32)";
pub const REGISTRATION_TUPLE: &str =
    "(bytes32,bytes32,bytes32,address,address,bytes32,bytes32,uint64)";
/// "P" the quote binding of the kernel: registry root, release set and DMA
/// posture (nonos.attest.bind.v4).
pub const POSTURE_TUPLE: &str = "(bytes32,bytes32,uint8,bool,uint32,uint32)";
