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

mod accessory;
mod accessory_click;
#[cfg(feature = "agentproof-headless")]
pub mod agentproof;
mod app_impl;
mod app_impl_manifest;
mod app_impl_on_event;
mod app_impl_on_tick;
mod app_impl_paint;
mod close_tab;
mod damage;
mod drop_key;
mod front;
mod front_jobs;
mod front_world;
pub(crate) mod key_timing;
mod new;
mod palette_act;
mod palette_key;
mod palette_pick;
mod palette_ptr;
mod pointer;
mod rail_click;
mod rail_repaint;
mod rail_wheel;
mod release_start;
#[cfg(feature = "nonos-autorun-selftest")]
pub mod selftest;
mod split_keys;
mod store_start;
mod tabs;
mod take_handed;
mod types;
pub(crate) mod uptime_row;

pub(crate) use tabs::MAX_TABS;
pub use types::Terminal;
