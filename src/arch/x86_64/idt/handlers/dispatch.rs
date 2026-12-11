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

//! Re-exports the dispatch targets: `handle_exception` (the trap contract
//! bridge) and the IRQ, syscall and other vector handlers.

pub(crate) use super::contract_bridge::dispatch_via_contract as handle_exception;
pub(crate) use super::dispatch_other::{handle_irq, handle_other, handle_syscall};
