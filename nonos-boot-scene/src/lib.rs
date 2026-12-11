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

//! The boot scene: the NØNOS Ø as a solid in a software ray marcher, lit,
//! mirrored on a polished floor, glowing and ringed by particles, drawn
//! straight into a framebuffer with no GPU and no standard library. Each loader
//! stage is a beat of the scene; a refusal is a still, calm frame.

#![no_std]

extern crate alloc;

pub mod approx;
mod atlas;
mod backlight;
pub mod bake;
pub mod beat;
mod cell;
mod cipher;
mod composite;
#[cfg(feature = "bake")]
mod deflate;
mod fastfield;
pub mod frame;
mod front;
pub mod glyphs;
mod lanes;
pub mod light;
pub mod look;
pub mod math;
#[cfg(feature = "bake")]
pub mod pack;
mod pack_span;
pub mod particles;
mod place;
mod post;
mod qrays;
pub mod ray;
mod rays;
pub mod relight;
pub mod runtime;
pub mod scene;
pub mod solid;
mod sprites;
pub mod tile;

pub use atlas::Atlas;
pub use beat::{Beat, Moment};
pub use scene::render;
