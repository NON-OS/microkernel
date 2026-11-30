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

#[cfg(feature = "desktop-dock")]
use super::layout::bottom_dock_rect;
use crate::state::Context;

mod clear_overlay;
mod constants;
mod frame;
mod sent;
mod show;

pub use frame::{paint_chrome, paint_chrome_in};
pub use show::Changed;

/// The chrome band: everything the shell draws over the windows.
pub(super) fn paint_over_windows(ctx: &mut Context) {
    // The lock screen is opaque over everything and alone: nothing else of
    // the chrome, toasts included, is drawn while it is up.
    if super::lock::paint_screen(ctx) {
        return;
    }
    clear_overlay::clear_overlay(ctx);
    super::topbar::paint(ctx);
    // A dragged icon rides under the cursor, over every window, until it is
    // dropped.
    super::desktop_icons::paint_drag_ghost(ctx);
    #[cfg(feature = "desktop-dock")]
    if ctx.taskbar.visible {
        super::panel::shadow_panel(
            ctx,
            bottom_dock_rect(ctx.width, ctx.height),
            super::palette::R_DOCK,
            super::palette::DOCK,
            super::palette::LINE,
        );
        super::paint_bottom_taskbar(ctx);
    }
    #[cfg(feature = "desktop-dock")]
    if ctx.launchpad_ui.launchpad {
        super::launchpad::paint_launchpad(ctx);
    }
    // The right-click menu floats above everything else, dock included.
    super::desktop_menu::paint(ctx);
    super::menubar_menu::paint(ctx);
    // The switcher's strip, over the menus it closed and under every prompt.
    super::switch::paint_switcher(ctx);
    // The consent modal draws last so it sits above every other layer.
    super::consent::paint_consent(ctx);
    super::pkg_consent::paint_pkg_consent(ctx);
    super::live_prompt::paint_live_prompt(ctx);
    super::delete_prompt::paint_delete_prompt(ctx);
    super::toasts::paint_in_chrome(ctx);
    // Over the toasts: the confirmation is the system's, their words are not.
    super::power_off::paint_power_off(ctx);
    super::input_menu::paint_input_menu(ctx);
    // Last of all: the system's prompt and the hidden screen cover everything above.
    super::attention::paint(ctx);
    // The passphrase prompt over all of it.
    super::lock::paint_prompt(ctx);
}
