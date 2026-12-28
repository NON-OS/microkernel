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

/*
 * The files of the Wayland bridge, at the crate root where their `crate::`
 * paths look for them: the wire, keys and pointer, damage, the scene.
 */
#[path = "../../capsule_linux/src/linux/wayland/args.rs"]
pub mod args;
#[path = "../../capsule_linux/src/linux/wayland/frame_len.rs"]
pub mod frame_len;
#[path = "../../capsule_linux/src/linux/guest/memfd_spans.rs"]
pub mod memfd_spans;
#[path = "../../capsule_linux/src/linux/wayland/opaque.rs"]
pub mod opaque;
#[path = "../../capsule_linux/src/linux/wayland/shm_fit.rs"]
pub mod shm_fit;
#[path = "../../capsule_linux/src/linux/wayland/object.rs"]
pub mod wayland_object;
#[path = "../../capsule_linux/src/linux/wayland/wire.rs"]
pub mod wire;

/* A key as the Linux key it came from, and the modifiers it carries. */
#[path = "../../capsule_linux/src/linux/wayland/evdev.rs"]
pub mod evdev;
#[path = "../../capsule_linux/src/linux/wayland/evdev_keys.rs"]
pub mod evdev_keys;
#[path = "../../capsule_linux/src/linux/wayland/held_keys.rs"]
pub mod held_keys;
#[path = "../../capsule_linux/src/linux/wayland/keymap_extra.rs"]
pub mod keymap_extra;
#[path = "../../capsule_linux/src/linux/wayland/pointer_codes.rs"]
pub mod pointer_codes;

#[path = "../../capsule_linux/src/linux/wayland/damage.rs"]
pub mod damage;
#[path = "../../capsule_linux/src/linux/wayland/damage_box.rs"]
pub mod damage_box;
#[path = "../../capsule_linux/src/linux/wayland/damage_boxes.rs"]
pub mod damage_boxes;
/// What any boxes a client names must leave, for the tests and the fuzz target.
pub mod damage_boxes_check;
#[path = "../../capsule_linux/src/linux/wayland/damage_lay.rs"]
pub mod damage_lay;
#[path = "../../capsule_linux/src/linux/wayland/damage_scale.rs"]
pub mod damage_scale;
#[path = "../../capsule_linux/src/linux/unix/give_rule.rs"]
pub mod display_give;
#[path = "../../capsule_linux/src/linux/unix/path_rule.rs"]
pub mod display_path;
#[path = "../../capsule_linux/src/linux/unix/ready_rule.rs"]
pub mod display_ready;
#[path = "../../capsule_linux/src/linux/wayland/frame_cost.rs"]
pub mod frame_cost;
#[path = "../../capsule_linux/src/linux/wayland/present/crop.rs"]
pub mod geometry_crop;
#[path = "../../capsule_linux/src/linux/wayland/kde_mode.rs"]
pub mod kde_mode;
#[path = "../../capsule_linux/src/linux/guest/mem_rows.rs"]
pub mod mem_rows;
#[path = "../../capsule_linux/src/linux/net/poll/answer.rs"]
pub mod poll_answer;
#[path = "../../capsule_linux/src/linux/wayland/swap_copy.rs"]
pub mod swap_copy;
#[path = "../../capsule_linux/src/linux/wayland/input/cursor_code.rs"]
pub mod wayland_cursor_code;
#[path = "../../capsule_linux/src/linux/wayland/focus_step.rs"]
pub mod wayland_focus_step;
#[path = "../../capsule_linux/src/linux/wayland/present/pinned/rule.rs"]
pub mod wayland_pinned;
#[path = "../../capsule_linux/src/linux/wayland/region_cover.rs"]
pub mod wayland_region_cover;
#[path = "../../capsule_linux/src/linux/wayland/toplevel/title_line.rs"]
pub mod wayland_title_line;
#[path = "../../capsule_linux/src/linux/wayland/toplevel/size.rs"]
pub mod wayland_toplevel_size;
#[path = "../../capsule_linux/src/linux/wayland/xkb_mods.rs"]
pub mod xkb_mods;

/* A guest window full screen and back, and taken down when it ends. */
#[path = "../../capsule_linux/src/linux/wayland/configure.rs"]
pub mod configure;
#[path = "../../capsule_linux/src/linux/wayland/fit/mod.rs"]
pub mod fit;
#[path = "../../capsule_linux/src/linux/wayland/ops.rs"]
pub mod ops;
#[path = "../../capsule_linux/src/linux/wayland/out.rs"]
pub mod out;
#[path = "../../capsule_linux/src/linux/wayland/reshape.rs"]
pub mod reshape;
#[path = "../../capsule_linux/src/linux/wayland/scene_pixels.rs"]
pub mod scene_pixels;
pub mod scene_pixels_map;
pub mod wayland_clip;
pub use wayland_clip as clip;
pub mod wayland_dnd;
pub mod wayland_frame;
pub mod wayland_popup;
pub mod wayland_sub;
#[path = "../../capsule_linux/src/linux/wayland/window_front/ids.rs"]
pub mod window_ids;
#[path = "../../capsule_linux/src/linux/wayland/window_life/mod.rs"]
pub mod window_life;
