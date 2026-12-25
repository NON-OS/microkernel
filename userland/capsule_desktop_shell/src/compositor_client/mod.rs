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

pub mod brightness;
pub mod cursor_shape;
pub mod damage_commit;
pub mod display_info;
pub mod frame_trace;
pub mod health;
pub mod input_sources;
pub mod lid;
pub mod output_rects;
pub mod output_safe;
pub mod present_body;
pub mod present_layer;
pub mod scene_remove_band;
pub mod scene_submit;
pub mod wire;

pub use damage_commit::push_damage_commit;
pub use display_info::query as query_display_info;
pub use health::healthcheck;
pub use present_layer::push_present_layer;
pub use scene_submit::{push_scene_submit, push_scene_submit_as};
