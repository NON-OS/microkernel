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

//! The install in flight: a disk-writer session or a read-back, advanced
//! one budget per tick so the window keeps painting.

mod advance;
pub mod finish;
mod plan;
mod plan_keep;
mod prepare;
pub mod removal;
mod start;
mod tick;
mod work;

pub use prepare::{prepare, replan};
pub use removal::prepare_removal;
pub use start::start;
pub use tick::tick;
pub use work::{Job, Phase};
