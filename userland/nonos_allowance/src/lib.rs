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

//! Agent allowances. An owner allows an agent to pay up to a limit of NOX
//! to the recipients it names, from one of the keys of the owner (`table`); the
//! keyring signs the payment of an agent only if it is a NOX `transfer` (`erc20`)
//! that the allowance covers, and records each one it refuses (`log`). The
//! ops that reach it are in `wire`.

#![no_std]

extern crate alloc;

pub mod ask;
pub mod client;
pub mod erc20;
pub mod log;
pub mod refusal;
pub mod rule;
pub mod table;
pub mod wire;
pub mod wire_refused;

pub use ask::Ask;
pub use log::{Log, Refused};
pub use refusal::Refusal;
pub use table::{Allowance, Table};
