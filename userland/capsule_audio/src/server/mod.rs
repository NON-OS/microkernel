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

mod announce;
mod dispatch;
mod ops;
pub mod proto;
pub mod pump;
pub mod pump_ahead;
mod pump_gate;
mod pump_mix;
pub mod pump_rule;
mod pump_state;
pub mod refuse_rule;
mod ring;
mod run;
mod serve;
pub mod streams;
mod tidy;
pub mod tone;

pub use dispatch::{handle, no_sink};
pub use run::run;
