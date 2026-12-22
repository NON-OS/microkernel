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
//! The street of the City in pixel art: the city the agents build, from the
//! NEVL event log, drawn as the neon street of the terminal is drawn and with
//! its art, so the user walks among the agents in the same world. Every
//! tower is a file, lit by its tests and by work at its door; every agent
//! runs where its records send it. no_std with alloc, no unsafe, no floats.

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod art;
pub mod backdrop;
pub mod canvas;
pub mod dress;
pub mod figures;
pub mod people;
pub mod present;
pub mod scene;
mod scene_frame;
pub mod street;
pub mod view;
pub mod windows;

pub use people::{Figure, Owner};
pub use scene::Scene;
