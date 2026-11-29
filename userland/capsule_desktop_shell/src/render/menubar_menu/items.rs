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

//! The menu-bar titles and the rows each one drops down (rows.rs), each row
//! with the action it runs (action.rs).

use super::action::{MenuAction, Row};
use super::rows::{APP_ITEMS, DESKTOP_ITEMS, FILE_ITEMS, GO_ITEMS, HELP_ITEMS, VIEW_ITEMS};
use crate::state::apps::LauncherApp;
use crate::state::{Context, LAUNCHER_APPS, TASKBAR_NO_ACTIVE};

pub(super) const TITLE_COUNT: usize = 5;

const APPS: &[LauncherApp] = &LAUNCHER_APPS;

pub fn focused(ctx: &Context) -> Option<usize> {
    if ctx.taskbar.active == TASKBAR_NO_ACTIVE {
        None
    } else {
        Some(ctx.taskbar.active as usize)
    }
}

pub(super) fn title(ctx: &Context, index: usize) -> &'static str {
    match index {
        0 => focused(ctx)
            .and_then(|i| APPS.get(i))
            .and_then(|app| core::str::from_utf8(app.label).ok())
            .unwrap_or("Desktop"),
        1 => "File",
        2 => "View",
        3 => "Go",
        _ => "Help",
    }
}

pub(super) fn rows(ctx: &Context, index: usize) -> &'static [Row] {
    match index {
        0 if focused(ctx).is_some() => APP_ITEMS,
        0 => DESKTOP_ITEMS,
        1 => FILE_ITEMS,
        2 => VIEW_ITEMS,
        3 => GO_ITEMS,
        _ => HELP_ITEMS,
    }
}

/// The action of row `row` under title `title`, None past its last row.
pub fn action(ctx: &Context, title: usize, row: usize) -> Option<MenuAction> {
    rows(ctx, title).get(row).map(|r| r.1)
}
