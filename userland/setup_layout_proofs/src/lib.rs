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
//! Host proofs using the production layout, input and rendering sources.
extern crate alloc;
extern crate self as nonos_brand;
#[path = "../../capsule_install/brand/src/faces.rs"]
mod faces;
#[path = "../../capsule_install/brand/src/labels.rs"]
mod labels;
#[path = "../../capsule_install/brand/src/logo.rs"]
mod logo;
#[path = "../../capsule_install/brand/src/palette.rs"]
pub mod palette;
#[path = "../../capsule_install/brand/src/pixels.rs"]
mod pixels;
#[path = "../../capsule_install/brand/src/release.rs"]
mod release;
#[path = "../../capsule_install/brand/src/scale.rs"]
pub mod scale;
#[path = "../../capsule_install/brand/src/screen/mod.rs"]
pub mod screen;
#[path = "../../capsule_install/brand/src/type_set.rs"]
mod type_set;
pub use faces::Face;
pub use labels::{label, label_w, marker};
pub use logo::{logo, logo_w};
pub use release::release;
pub use screen::layout as wizard_layout;
pub use type_set::{ascent, line_h, measure, text};
#[path = "../../compositor/src/setup/canvas_scale.rs"]
pub mod canvas_scale;
#[cfg(test)]
#[path = "../../../src/kernel_core/init/framebuffer/hidpi.rs"]
pub mod kernel_hidpi;
#[cfg(test)]
mod wizard_drive_tests;
#[cfg(test)]
mod wizard_render;

#[path = "wizard_server.rs"]
pub mod server;

#[path = "../../capsule_setup_wizard/src/qwen/labels.rs"]
pub mod qwen_labels;

#[path = "../../capsule_model_fetch/src/default_tier.rs"]
pub mod default_tier;
#[path = "../../capsule_model_fetch/src/need.rs"]
pub mod need;
#[path = "../../capsule_setup_wizard/src/qwen/default.rs"]
pub mod qwen_default;
#[path = "../../capsule_model_fetch/src/pins/mod.rs"]
pub mod qwen_pins;

#[cfg(test)]
mod lock_step_tests;
#[path = "../../capsule_setup_wizard/src/lock/mod.rs"]
pub mod wizard_lock;

#[path = "../../capsule_setup_wizard/src/render/screens/unsaved.rs"]
pub mod unsaved;

#[path = "../../capsule_setup_wizard/src/render/screens/keyboard_live.rs"]
pub mod keyboard_live;

pub use screen::row_bands;
#[cfg(test)]
mod commits_tests;
#[cfg(test)]
mod copy_changed_tests;
#[cfg(test)]
mod row_bands_tests;

#[path = "../../capsule_setup_wizard/src/setup/mapped.rs"]
pub mod setup_mapped;
#[cfg(test)]
mod setup_mapped_tests;

pub mod installer;

#[cfg(test)]
mod displays;
#[cfg(test)]
mod glyph_edge_tests;
#[cfg(test)]
mod hidpi_tests;
#[cfg(test)]
mod installer_cut_tests;
#[cfg(test)]
mod installer_fit_tests;
#[cfg(test)]
mod installer_layout_tests;
#[cfg(test)]
mod installer_rescan_tests;
#[cfg(test)]
mod installer_wrap_tests;
#[cfg(test)]
mod keyboard_live_tests;
#[cfg(test)]
mod literals;
#[cfg(test)]
mod name_tests;
#[cfg(test)]
mod proofs_subtitle_tests;
#[cfg(test)]
mod qwen_default_tests;
#[cfg(test)]
mod scale_tests;
#[cfg(test)]
mod unsaved_tests;
#[cfg(test)]
mod wizard_fit_tests;
#[cfg(test)]
mod wizard_layout_tests;
