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
//! The street view: the city at the height of a person, drawn in perspective by
//! an integer software rasterizer with a depth buffer, its agents walking
//! between the files they write, and the owner walking among them.

mod avatar;
pub mod camera;
pub mod clip;
pub mod draw;
mod features;
mod figure;
mod glow;
mod ground;
mod landmarks;
mod paving;
mod people;
mod place;
pub mod radar;
pub mod raster;
pub mod reach;
mod rig;
pub mod road;
pub mod scene;
pub mod stride;
pub mod surface;
mod tags;
pub mod target;
mod texel;
mod tower;
pub mod trig;
pub mod walk;

pub use avatar::{Person, Pose};
pub use camera::Camera;
pub use glow::project_glow;
pub use place::{building_base, plot_centre, tile_centre, TILE};
pub use rig::{camera, Walker, BACK, OWNER};
pub use scene::render_street;
pub use tags::{tags, Tag, TAG_REACH};
pub use walk::{where_is, WALK_MS};
