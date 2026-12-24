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
//! The City as a neon megacity at night: the city the agents build, from
//! the NEVL event log, drawn isometric in software to the art bible
//! (docs/art-bible.md). Geometry is drawn into buffers of albedo, light,
//! depth, kind and height; then the wet streets, bloom, light, fog and
//! haze. no_std with alloc, no unsafe, no floats.

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod ascii;
pub mod ascii_cells;
pub mod ascii_face;
pub mod ascii_letters;
pub mod ascii_over;
pub mod ascii_present;
pub mod avatar;
pub mod bloom;
mod box_blur;
pub mod building;
pub mod chunks;
pub mod conduit;
pub mod crowd;
pub mod crown;
mod dirty_runs;
pub mod drones;
pub mod facade;
pub mod far;
pub mod figures;
pub mod focus;
pub mod furniture;
pub mod gbuf;
pub mod glyphs;
pub mod ground;
pub mod hall;
pub mod harbour;
pub mod iso;
pub mod lamps;
pub mod layer_part;
pub mod light;
pub mod marks;
pub mod palette;
pub mod paths;
pub mod plant;
pub mod plate;
pub mod present;
pub mod prism;
pub mod relight;
mod relight_scratch;
mod relight_step;
pub mod render;
mod render_frame;
pub mod roof;
pub mod rooms;
pub mod sea;
pub mod shape;
pub mod sight;
pub mod sign;
pub mod sprite_pack;
pub mod still;
pub mod style;
pub mod tower;
pub mod tower_kept;
pub mod tower_sprite;
pub mod towers;
pub mod wet;

pub use render::Neon;
