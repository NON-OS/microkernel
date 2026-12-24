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

//! Suspend, the firmware's half, behind the project's switch (`switch.rs`);
//! and what the machine offers for sleep, said once at boot (`seen.rs`).

mod hardware;
pub mod lpit;
mod s3;
mod s3_words;
pub mod seen;
mod switch;

pub use s3::{idle, s3};
pub use switch::SUSPEND;
