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

//! A program that has stopped reading its messages, named on serial by a
//! development kernel (look.rs, rule.rs), from what the system call path
//! and the timer stamp (record.rs). Built only with `nonos-dev-attest`, so a
//! release has neither the stamps nor the look.

mod look;
mod record;
pub mod rule;

pub use look::look;
pub use record::{drained, enter, leave, user_tick};
