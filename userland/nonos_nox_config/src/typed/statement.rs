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

//! What a bonded machine asserts: a listing, a receipt, a score, a bounty
//! claim or a jury vote, signed by its operator key and slashable on chain
//! if it equivocates or contradicts the attestation of the machine
//! (abi/NOX_WORK_V1.md section 4).

use super::TypedData;
use crate::domain::BOND;
use crate::hex::hex32;

pub const STATEMENT: TypedData = TypedData {
    type_string: "Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,\
bytes32 body,bytes32 release,uint32 attestation)",
    typehash: hex32("bf243e78bed2fab9e21076f3679039139c8f60480e9ef6b286d9ccb06e7154e0"),
    domain: &BOND,
    fields: 7,
};

/// The Statement kinds, the uint8 its second field carries.
pub const STATEMENT_LISTING: u8 = 1;
pub const STATEMENT_RECEIPT: u8 = 2;
pub const STATEMENT_SCORE: u8 = 3;
pub const STATEMENT_CLAIM: u8 = 4;
pub const STATEMENT_VOTE: u8 = 5;
