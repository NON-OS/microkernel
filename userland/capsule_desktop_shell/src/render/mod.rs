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

pub mod attention;
pub mod back_refused;
pub mod band_frame;
pub mod blit;
mod blit_mean;
mod blit_over;
#[cfg(feature = "desktop-dock")]
mod bottom_taskbar;
mod cap_names;
mod cap_table;
mod changed_rows;
pub mod chrome;
pub mod consent;
mod delete_prompt;
pub mod desktop_icons;
pub mod desktop_menu;
mod dialog_kit;
mod dialog_text;
#[cfg(feature = "desktop-dock")]
mod dock_marks;
#[cfg(feature = "desktop-dock")]
mod dock_view;
pub mod fill;
mod icons;
mod input_menu;
pub mod launchpad;
mod layer;
pub mod layout;
pub mod live_prompt;
pub mod lock;
pub mod measure_aa;
mod menu_view;
pub mod menubar_menu;
mod off_tile;
#[cfg(feature = "desktop-dock")]
mod page_tabs;
pub mod palette;
pub mod panel;
pub mod pkg_consent;
mod power_off;
mod prompt_buttons;
mod prompt_view;
pub mod prompts;
mod review_prompt;
#[cfg(feature = "desktop-dock")]
pub mod shadow_reach;
pub mod surface;
pub(crate) mod switch;
pub mod text_aa;
pub mod tip_view;
mod toast_view;
pub mod toasts;
pub mod topbar;
mod trust_prompt;
pub mod ui_font;
mod whole_frame;
mod whole_prompt;

#[cfg(feature = "desktop-dock")]
pub use bottom_taskbar::{dock_lit, dock_tile_hit, paint_bottom_taskbar};
pub use chrome::{band, paint_chrome, paint_chrome_in, paint_chrome_parts, Changed};
pub use icons::draw_app_icon;
#[cfg(feature = "desktop-dock")]
pub use icons::draw_tool_icon;
pub use layout::menubar_rect;
pub use toasts::sync_toast_layer;
