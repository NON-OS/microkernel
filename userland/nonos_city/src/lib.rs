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
//! The city: the software the agents of a user build, drawn as a city grown
//! only from the NEVL event log. `world` folds records into the city
//! state; `render` draws that state, isometric, into an ARGB frame.

#![no_std]

extern crate alloc;

pub mod recorder;
pub mod render;
mod stats;
pub mod world;

pub use recorder::Tape;
pub use render::{render, render_with, Frame, Renderer, LAYER_MAX};
pub use stats::Stats;
pub use world::City;
