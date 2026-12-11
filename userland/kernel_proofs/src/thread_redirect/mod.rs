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

//! The decision of MkThreadRedirect (src/process/redirect/decide.rs), the
//! the file of kernel: every refusal in adr/0002-thread-redirect.md table
//! and the order the call asks in; and the SME of the aarch64 delivery and
//! TPIDR2_EL0 hand-over (arm/).

pub mod arm;
#[cfg(test)]
mod call_tests;
#[path = "../../../../src/process/redirect/decide.rs"]
pub mod decide;
#[cfg(test)]
mod fpu_entry_tests;
#[cfg(test)]
mod slot_tests;
#[path = "../../../../src/process/redirect/slots.rs"]
pub mod slots;
#[cfg(test)]
mod tests;
