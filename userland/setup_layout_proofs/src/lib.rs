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

//! Host proofs for first-boot setup and the layouts of the installer. The brand
//! crate scale and text files, the compositor canvas rule and each
//! layout are the real sources, included by #[path]. The layouts name the
//! brand as `nonos_brand::`, so this crate answers to that name too, with the
//! the files of the brand at its root where their `super::` paths expect them.

extern crate alloc;
extern crate self as nonos_brand;

// The brand: its scale, palette, faces and the text measures built on them.
#[path = "../../capsule_install/brand/src/scale.rs"]
pub mod scale;

#[path = "../../capsule_install/brand/src/palette.rs"]
pub mod palette;

#[path = "../../capsule_install/brand/src/faces.rs"]
mod faces;

#[path = "../../capsule_install/brand/src/type_set.rs"]
mod type_set;

#[path = "../../capsule_install/brand/src/labels.rs"]
mod labels;

#[path = "../../capsule_install/brand/src/release.rs"]
mod release;

pub use faces::Face;
pub use labels::{label, label_w, marker};
pub use release::release;
pub use type_set::{line_h, measure, text};

// The rule of the compositor for which screens get a half-size canvas.
#[path = "../../compositor/src/setup/canvas_scale.rs"]
pub mod canvas_scale;

// The kernel boot console copy of the same rule.
#[cfg(test)]
#[path = "../../../src/kernel_core/init/framebuffer/hidpi.rs"]
pub mod kernel_hidpi;

// First-boot setup layout, its step names and the Qwen tier names.
#[path = "../../capsule_setup_wizard/src/render/layout.rs"]
pub mod wizard_layout;

#[path = "../../capsule_setup_wizard/src/render/theme.rs"]
pub mod wizard_theme;

#[path = "../../capsule_setup_wizard/src/qwen/labels.rs"]
pub mod qwen_labels;

// The Qwen step offer and starting row, over the real pins; `need` sits
// beside it, as in setup, so `super::need` is the rule of the fetcher.
#[path = "../../capsule_setup_wizard/src/qwen/default.rs"]
pub mod qwen_default;
#[path = "../../capsule_model_fetch/src/need.rs"]
pub mod need;
#[path = "../../capsule_model_fetch/src/default_tier.rs"]
pub mod default_tier;
#[path = "../../capsule_model_fetch/src/pins/mod.rs"]
pub mod qwen_pins;

// The answers the settings service refused, as the review names them.
// The lock screen step: typed twice, held until the review sends it.
#[path = "../../capsule_setup_wizard/src/lock/mod.rs"]
pub mod wizard_lock;
#[cfg(test)]
mod lock_step_tests;

#[path = "../../capsule_setup_wizard/src/render/screens/unsaved.rs"]
pub mod unsaved;

// When setup writes the keyboard layout: as the keyboard step is confirmed.
#[path = "../../capsule_setup_wizard/src/render/screens/keyboard_live.rs"]
pub mod keyboard_live;

// The rows of a setup frame that changed, as the bands setup commits.
#[path = "../../capsule_setup_wizard/src/render/row_bands.rs"]
pub mod row_bands;
#[cfg(test)]
mod row_bands_tests;

// What setup takes a map answer and the shape of the display for.
#[path = "../../capsule_setup_wizard/src/setup/mapped.rs"]
pub mod setup_mapped;
#[cfg(test)]
mod setup_mapped_tests;

// The sizes of the installer, full-screen layout, text placement and wrap.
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
