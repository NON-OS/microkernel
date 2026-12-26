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

//! Choosing the NIC the stack binds: the candidates, the pass that finds the
//! first with its link up, and the bind itself.

mod bound;
mod candidates;
pub mod card_wait;
mod discover;
mod log;
mod no_card;
mod reevaluate;
pub mod sweep;

pub use bound::bound_port;
pub use no_card::{check as no_card_check, no_card};
pub use reevaluate::reevaluate;
