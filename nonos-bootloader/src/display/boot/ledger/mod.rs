// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The checks of the kernel as they run: a line for each, what it found and
//! its measured time, on the display and as lines. It only shows what the
//! loader found; it decides nothing.

mod beat;
pub mod clock;
pub mod live;
mod mirror;
mod model;
mod passed;
mod said;
mod state;
mod view;

pub use beat::settle;
pub use clock::calibrate;
pub use said::version_seen;
pub use state::{IMAGE, MEASURE, PROOF, ROLLBACK, SIGNATURE};
