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
//! Why a step failed.

use nonos_receipt::Error;
use nsh_attest::Refusal;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Why {
    /// The bytes are not an NRC v1 receipt there (abi/receipt_chain.md §2).
    Format(Error),
    /// A value differs from the one it must equal.
    Differs,
    /// A value that must be present is zero or missing.
    Absent,
    /// A count or number outside what the link allows.
    OutOfRange(u64),
    /// A sealed test whose outcome is not pass, by its index in the link.
    NotPassed(usize),
    /// The document of the quote, refused by the attestation parser.
    Attest(Refusal),
    /// An attachment no link field binds, so the receipt id says nothing of it.
    Unbound,
}
