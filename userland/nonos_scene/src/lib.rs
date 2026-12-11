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

//! The world of the terminal: a neon city street at dusk, in pixel art two
//! square pixels to a character cell, along which the player shinobi
//! runs to the places the machine is used from.
//!
//! The art is drawn in code (`art/city/draw_*.py`) into palette-indexed images built
//! in (`npx`, `art`). Each frame the still backdrop (`backdrop`) is drawn
//! again only when the camera or a window moved; over it go the motes
//! (`motes`), the street lights (`lamps`), the places' things (`props`),
//! the steam (`steam`), the figure (`walk`) and the words (`hint`), and
//! `encode` writes only the cells that changed. Every light and moving
//! thing is driven by the counters of the machine (`drive`). The renderer reads
//! no clock and no counters: its caller drives it. `no_std` with `alloc`,
//! no `unsafe`, no floating-point library.

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod drive;
pub mod encode;
pub mod math;
pub mod npx;

mod art;
mod backdrop;
mod beacon;
mod canvas;
mod cell;
mod colour;
mod dust;
mod font;
mod frame;
mod hero;
mod hint;
mod lamps;
mod motes;
mod pen;
mod props;
mod renderer;
mod renderer_new;
mod spot;
mod steam;
mod street;
mod ticker;
mod walk;
mod windows;
mod work;

pub use cell::{Cell, Inputs, BLANK, LAMPS, WINDOWS};
pub use renderer::Renderer;
pub use spot::Spot;
