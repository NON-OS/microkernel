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
//! Adapting a drafter to the machine it runs on (T11): a head adapter
//! (`head`) trained on the tokens of the target model (`train`), kept as a
//! file named by its digest (`file`); the finished answers of the target kept
//! as lessons (`lessons`) and learned from while the machine is idle
//! (`night`).

mod file;
pub mod head;
pub mod lessons;
pub mod night;
mod top;
pub mod train;

pub use head::{Head, CANDIDATES, RANK};
pub use lessons::{Lesson, Lessons};
pub use night::{night, Night};
pub use top::top;
