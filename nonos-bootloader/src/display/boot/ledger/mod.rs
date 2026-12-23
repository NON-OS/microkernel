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

//! The boot as an instrument: a black field on the shared frame grid, the
//! Ø whose stroke draws itself as the checks complete, and a ledger of the
//! real checks with their real values. It only shows what the loader found;
//! it decides nothing.

mod beat;
mod clock;
mod field;
mod lines;
pub mod live;
mod mirror;
mod model;
mod render;
mod state;
mod stroke;
mod tone;
mod verdict;

pub use beat::{settle, verified};
pub use clock::calibrate;
pub use model::{Ledger, Line, Outcome, Status, ARRIVE_MS, FILL_MS, LINES};
pub use render::{draw_band, draw_ledger};
pub use state::{IMAGE, MEASURE, PROOF, ROLLBACK, SIGNATURE};
