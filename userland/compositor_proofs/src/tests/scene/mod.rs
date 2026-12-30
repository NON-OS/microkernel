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

//! The scene table, damage and how a frame is repainted from them.

mod answer_rule_tests;
mod answers_tests;
mod attach_cache_tests;
mod attach_exit_tests;
pub(crate) mod attach_kernel;
mod attach_reap_tests;
mod attach_rig;
mod attach_tests;
mod band_remove_tests;
pub(crate) mod bound_model;
mod bound_session_tests;
mod bound_tests;
mod coalesce_tests;
mod content_flat_tests;
mod content_tests;
mod cursor_overlay_tests;
mod cursor_shape_ask_tests;
mod cursor_shape_desk_tests;
mod cursor_shape_tests;
mod damage_cover;
mod damage_edge_tests;
mod damage_full_tests;
mod damage_tests;
mod drag_full_tests;
mod flip_submit_tests;
mod foreign_attach;
mod foreign_cursor_tests;
mod foreign_desk;
mod foreign_desk_assert;
mod foreign_desk_check;
mod foreign_desk_frame;
mod foreign_kernel;
mod foreign_pixel_tests;
mod foreign_shadow_tests;
mod frame_check;
pub(crate) mod frame_model;
pub(crate) mod frame_util;
mod heal_rig;
mod heal_tests;
mod hidden_tests;
mod indicator_tests;
mod move_damage_tests;
pub(crate) mod multi_rig;
mod multi_window_tests;
mod opacity_read_tests;
mod opaque_cull_tests;
mod opaque_tile_tests;
mod raise_tests;
mod raw_net_light_tests;
mod repaint_area_tests;
mod repaint_blank_tests;
mod repaint_burst_tests;
mod repaint_frame;
mod repaint_raise_tests;
mod repaint_random_tests;
mod repaint_reap_tests;
mod repaint_rig;
mod repaint_tests;
mod short_memory_tests;
mod stacking_band_tests;
mod stacking_click_tests;
mod stacking_rig;
mod stacking_tests;
