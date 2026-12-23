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

//! The capability core with the random walk and the state checks over it,
//! mounted outside the tests for the cap_ipc fuzz target. The same files the
//! cap_core tests mount, so a step the fuzzer takes is a step they take.

#[path = "../../../../src/capabilities/core/mod.rs"]
pub mod core_rule;
pub mod index_inv;
pub mod invariants;
pub mod queue_inv;
pub mod wait_inv;
pub mod walk_ops;
pub mod walk_world;
