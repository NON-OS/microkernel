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

pub mod accessibility;
pub mod accessibility_get;
mod answers;
pub mod attach_argb;
pub mod brightness_get;
pub mod brightness_step;
pub mod cursor_shape;
pub mod cursor_update;
pub mod damage_commit;
pub mod display_hint;
pub mod display_info;
pub mod driver_call;
pub mod focus_set;
pub mod focus_set_window;
pub mod frame_time;
pub mod frame_trace;
pub mod health;
pub mod idle_blank;
pub mod indicator;
pub mod input_sources;
pub mod input_subscribe;
pub mod layer_content;
pub mod lid;
pub mod night_light;
pub mod output_arrangement;
pub mod output_layout;
pub mod output_notice;
pub mod output_rects;
pub mod output_safe;
pub mod output_scale;
pub mod present;
mod present_layer;
pub mod scanout_peer;
pub mod scene_remove;
pub mod scene_remove_band;
pub mod scene_remove_layer;
pub mod scene_submit;
pub mod scene_submit_layer;
pub mod screenshot;
pub mod set_vcp;
pub mod shell_only;
