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

//! The books of a staged spawn (ADR 0004): what holds them, by condition
//! of the reviews. The rule of a promise and of a claim that keeps the
//! reserve beyond it (memory/phys/allocator/promise_rule.rs).

#[path = "../../../../src/memory/phys/allocator/promise_rule.rs"]
pub mod promise_rule;

#[cfg(kani)]
mod reserve_kani;
#[cfg(test)]
mod reserve_tests;
