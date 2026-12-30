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
//! The city capsule: the window, its clock, its look at the machine, its
//! modes and the display drawn over the city.

mod act;
mod act_time;
mod agora;
mod agora_lines;
mod app;
mod app_look;
mod budget;
mod clock;
mod command;
mod deco;
mod fault;
mod feet;
mod frame_slow;
#[cfg(feature = "city-frametime")]
mod frame_spread;
mod frametime;
mod grade;
mod heap_say;
mod hud;
mod least;
mod log_room;
mod look;
mod look_lines;
mod looks;
mod looks_neon;
mod manifest;
mod mode;
mod paint;
mod recorder_lines;
mod recordings;
mod save_steps;
mod square;
mod store;
mod timeline;
mod window;

pub use app::CityApp;
