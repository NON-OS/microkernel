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
//! Agent allowances: what each agent may pay and to whom, and every
//! payment refused (nonos_allowance). The ops are server/handlers/agent.rs.
//! Allowances live for the run of the keyring: after a restart no agent may pay
//! until its owner allows it again.

pub use nonos_allowance::{Log, Table};

#[derive(Default)]
pub struct Agents {
    pub table: Table,
    pub log: Log,
}
