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

//! The erase passes over a range: the DoD, paranoid and Gutmann patterns,
//! and `sanitize`, which runs the one the set level names.

mod dod;
mod gutmann;
mod level;
mod paranoid;

pub use dod::dod_5220_erase;
pub(super) use dod::erase_seeded;
pub use gutmann::gutmann_erase;
pub use level::{sanitize, sanitize_slice};
pub use paranoid::paranoid_erase;
