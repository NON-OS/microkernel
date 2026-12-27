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

mod backoff;
pub mod canvas;
mod close_line;
pub mod desktop;
mod disk_health;
mod dispatch;
pub mod display_replay;
pub mod dock_clock;
pub mod dock_hooks;
#[cfg(feature = "desktop-dock")]
mod dock_sync;
pub mod grabs;
pub mod handlers;
mod input;
mod input_source;
mod installed_apps;
pub mod jack_follow;
mod launch_overdue;
pub mod lock;
mod packages;
mod paint_initial;
mod paste;
mod peer;
pub mod peer_follow;
pub mod peer_follow_rule;
mod peer_rule;
mod pointer_shape;
mod ready_to_block;
mod reap_tray;
mod refresh_taskbar;
pub mod repaint;
mod repaint_focus;
pub mod reshape;
pub mod respond;
mod retry_input_subscription;
mod retry_wm_subscription;
pub mod roots;
pub mod runner;
mod store_changed;
mod store_health;
mod terminal_reach;
mod tile_hover;
pub mod toast_clock;
pub mod trusted_band;
pub mod wallpaper_policy;
mod window_line;
pub mod wm_follow;
pub mod wm_follow_rule;
mod wm_notify;
mod wm_notify_switch;
mod wm_notify_toast;
mod wm_notify_track;

pub use runner::run;
