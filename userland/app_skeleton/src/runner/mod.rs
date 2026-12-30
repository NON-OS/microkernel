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

mod apply_drain;
mod asks;
mod boot;
pub mod boot_steps;
mod booted;
mod bring_back;
pub mod canvas_rule;
pub mod changed_band;
pub mod changed_runs;
pub mod chrome;
mod click_focus;
mod control;
mod control_frame;
mod decorations;
mod dispatch;
mod display_follow;
mod drag;
mod ensure_primed;
#[cfg(feature = "runtime")]
mod entry;
#[cfg(feature = "runtime")]
mod ephemeral;
#[cfg(feature = "runtime")]
mod fail;
mod finish_band;
pub mod first_shown;
mod fit_display;
pub mod fit_rule;
pub mod focus_change;
mod frame_finish;
#[cfg(feature = "runtime")]
mod frame_loop;
pub mod full_screen_ask;
pub mod half_fit;
mod held;
pub mod hide_steps;
pub mod hover_part;
mod idle;
pub mod idle_keys;
pub mod inbox;
pub mod min_size;
pub mod motion_follow;
pub mod no_window;
mod open_peers;
#[cfg(feature = "runtime")]
mod pace;
mod paint_draw;
mod paint_frame;
mod paint_hover;
mod paint_partial;
mod present_frame;
mod press_part;
mod prime_frame;
pub mod rect_ask;
mod rect_follow;
mod refresh_input;
mod reopen;
mod repaint;
mod request_id;
mod run_loop;
mod service_frame;
pub mod snap_rule;
pub mod swap_paint;
mod teardown;
pub mod teardown_steps;
pub mod text_follow;
mod theme_follow;
pub mod tick_grid;
#[cfg(feature = "runtime")]
mod unshown;
pub mod unshown_rule;
#[cfg(feature = "runtime")]
mod unstick;
#[cfg(feature = "runtime")]
mod unstick_rule;
mod window_ops;
pub mod work_rect;

#[cfg(feature = "runtime")]
pub use entry::run;
pub use run_loop::run_loop;
/// The theme choice of the policy store, taken into this process when it changes, for
/// a capsule that runs its own loop instead of `run_loop`. True when it changed.
pub use theme_follow::follow as follow_theme;
