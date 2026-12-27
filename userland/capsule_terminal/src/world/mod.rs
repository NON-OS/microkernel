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

//! The world: the neon street of the terminal, lit by the counters of the kernel.
//! Ctrl+` steps between it and the shell kept behind it. E acts where the
//! figure stands (`act`); a first start opens with a walkthrough (`guide`).

mod act;
pub(crate) mod book;
mod cells_paint;
mod counters;
mod damage;
mod door;
mod door_paint;
mod guide;
mod guide_card;
mod guide_paint;
mod guide_text;
mod handoff;
mod held;
mod keys;
mod log;
mod look;
mod new;
mod paint;
pub(crate) mod palette;
pub(in crate::world) mod panel;
mod reading;
pub mod rest_rule;
pub(crate) mod rooms;
mod shop;
mod taps;
mod text;
mod tick;
mod timing;
mod typed;
mod walk;
pub(crate) mod work;

mod state;

pub use state::World;
