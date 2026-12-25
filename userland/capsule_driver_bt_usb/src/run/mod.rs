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

//! The driver's main loop: the controller probed and brought up, bonds
//! kept, the desk asked, and every link driven and served until it ends.

mod bonds;
mod controller;
mod desk;
mod draw;
mod drive;
mod ended;
mod env;
mod env_desk;
mod finder;
mod kept;
mod links;
pub mod power;
mod probe;
mod say;
mod search;
mod serve;

pub use desk::Desk;
pub use drive::run;
pub use say::{digits, say};
