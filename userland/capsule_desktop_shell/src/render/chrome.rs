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
use crate::server::handlers::dialog_key::Prompt;
use crate::state::Context;

mod clear_overlay;
mod constants;
pub mod frame;
mod sent;
mod show;

pub use frame::{paint_chrome, paint_chrome_in, paint_chrome_parts};
pub use show::Changed;

/// The chrome band: everything the shell draws over the windows.
pub(super) fn paint_over_windows(ctx: &mut Context) {
    // The lock screen is over everything and alone: nothing else of
    // the chrome, toasts included, is drawn while it is up.
    if super::lock::paint_screen(ctx) {
        // The power-off question, asked by the Power key, over the lock.
        super::prompts::paint(ctx, |p| p == Prompt::PowerOff);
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
            ctx.palette.dock,
            ctx.palette.line,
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
    // The tooltip of the bar icon the pointer rests on, over the windows and
    // the dock, under the switcher, the toasts and every prompt.
    super::topbar::paint_tip(ctx);
    // The strip of the switcher, over the menus it closed and under every prompt.
    super::switch::paint_switcher(ctx);
    // The toasts carry the words of any app, so they go under every prompt and
    // are not drawn while one is up and the chrome is in the trusted band:
    // drawn over a permission prompt there, the text of a sender read as the
    // system (NKA-2026-107).
    super::toasts::paint_in_chrome(ctx, !crate::server::trusted_band::wants_band(ctx));
    // An app prompt that is up draws next, over every other layer but the
    // the prompts of the system.
    super::prompts::paint(ctx, Prompt::is_app);
    super::prompts::paint(ctx, |p| p == Prompt::PowerOff);
    super::input_menu::paint_input_menu(ctx);
    // Last of all: the system prompt and the hidden screen cover everything above.
    super::attention::paint(ctx);
    // The passphrase prompt over all of it.
    super::lock::paint_prompt(ctx);
}
