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

//! What each menu row does: each arm hands off to the action's own handler.

use crate::render::menubar_menu::{self, MenuAction};
use crate::server::desktop;
use crate::server::handlers::launcher_request::{self, LaunchOutcome};
use crate::state::{go_step, Context, GoStep, LAUNCHER_APPS};

pub(super) fn activate(ctx: &mut Context, action: MenuAction) {
    match action {
        MenuAction::FocusWindow => front_window(ctx),
        #[cfg(feature = "desktop-dock")]
        MenuAction::ShowLaunchpad => super::launchpad::open(ctx),
        MenuAction::About => launch(ctx, b"app.about"),
        MenuAction::DisplayInput => super::input_menu::open(ctx),
        MenuAction::PowerOff => super::power_off::ask(ctx),
        MenuAction::NewFolder => desktop::create_entry(ctx, false),
        MenuAction::NewFile => desktop::create_entry(ctx, true),
        MenuAction::OpenFiles => launch(ctx, b"app.file_manager"),
        #[cfg(feature = "desktop-dock")]
        MenuAction::ShowDock => crate::server::dock_hooks::reveal(ctx),
        MenuAction::RefreshDesktop => refresh_desktop(ctx),
        MenuAction::Terminal => launch(ctx, b"app.terminal"),
        MenuAction::Browser => launch(ctx, b"app.browser"),
        MenuAction::Settings => launch(ctx, b"app.settings"),
        MenuAction::Processes => launch(ctx, b"app.process_manager"),
    }
}

/// Bring an app's open window forward (restoring a minimised one), and open
/// a window only for an app with none, so a menu click is not a new window
/// every time.
fn launch(ctx: &mut Context, service: &[u8]) {
    let index = LAUNCHER_APPS.iter().position(|a| a.service == service);
    if let GoStep::Focus(i) = go_step(&ctx.taskbar, index) {
        if launcher_request::focus_app(ctx, i) == LaunchOutcome::Focused {
            return;
        }
    }
    crate::apps_off::open(ctx, service);
}

fn front_window(ctx: &mut Context) {
    let Some(index) = menubar_menu::focused(ctx) else {
        refresh_desktop(ctx);
        return;
    };
    if launcher_request::focus_app(ctx, index) == LaunchOutcome::Failed {
        let service = LAUNCHER_APPS[index].service;
        crate::apps_off::toast_failed(ctx, service, crate::server::toast_clock::now());
    }
}

fn refresh_desktop(ctx: &mut Context) {
    desktop::refresh(ctx);
}
