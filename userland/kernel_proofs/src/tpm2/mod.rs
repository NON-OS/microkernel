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

//! The one parser of the TPM2 table, and the rule that says a window holds a TPM,
//! and what memory a CRB part answers on, included by path as the kernel
//! builds them.

#[cfg(test)]
#[path = "../../../../src/security/tpm/transport/ident_rule.rs"]
mod ident_rule;
#[path = "../../../../src/security/tpm/crb/regs.rs"]
pub mod regs;
#[path = "../../../../src/security/tpm/crb/reach_rule.rs"]
pub mod reach_rule;
#[path = "../../../../src/security/tpm/transport/tpm2_start.rs"]
pub mod tpm2_start;
#[path = "../../../../src/security/tpm/transport/tpm2_table.rs"]
pub mod tpm2_table;

#[cfg(test)]
mod ident_tests;
#[cfg(test)]
mod reach_tests;
#[cfg(test)]
mod regs_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "../../../../src/security/tpm/vendor_parse.rs"]
mod vendor_parse;
#[cfg(test)]
mod vendor_tests;
