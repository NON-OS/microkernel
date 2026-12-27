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
//! net.sockets' connects in flight, its own source file by file: the
//! table, what one look decides, how each is answered, and what a close
//! does to a connect still waiting.

#[path = "../../../capsule_net_sockets/src/server/handlers/connect/pending/advance.rs"]
pub mod advance;
#[path = "../../../capsule_net_sockets/src/server/handlers/connect/pending/cancel.rs"]
pub mod cancel;
#[path = "../../../capsule_net_sockets/src/server/handlers/connect/pending/settle.rs"]
pub mod settle;
#[path = "../../../capsule_net_sockets/src/server/handlers/connect/pending/start.rs"]
pub mod start;
#[path = "../../../capsule_net_sockets/src/server/handlers/connect/pending/table.rs"]
pub mod table;
#[path = "../../../capsule_net_sockets/src/server/handlers/connect/pending/verdict.rs"]
pub mod verdict;
#[path = "../../../capsule_net_sockets/src/server/handlers/connect/pending/why.rs"]
pub mod why;

pub use why::unstarted_status;

#[cfg(test)]
mod cancel_fixture;
#[cfg(test)]
mod cancel_tests;
#[cfg(test)]
mod failure_tests;
