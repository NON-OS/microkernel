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

//! The Home screen from the keyboard. Down and Tab move the focus to the next
//! control, the rail's rows, "View all" while it is live, then the document
//! rows; Up and Shift+Tab move it back; Enter acts on it as a press does.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_TAB, KEY_UP, MOD_SHIFT};

use super::pick::HomePick;
use super::state::{focus_at, set_focus_at, shown, HomeState, NAV_LABELS};

/// What a key on Home did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum FocusKey {
    Moved,
    Act(HomePick),
}

/// The controls of the walk while list `nav` is on show with `docs` rows.
fn walk(nav: usize, docs: usize) -> impl Iterator<Item = HomePick> {
    let navs = (0..NAV_LABELS.len()).map(HomePick::Nav);
    let view_all = (nav != 0).then_some(HomePick::ViewAll);
    navs.chain(view_all).chain((0..docs).map(HomePick::Doc))
}

/// The focused control, when it is on show.
pub(super) fn focused() -> Option<HomePick> {
    walk(HomeState::load().nav, shown()).nth(focus_at()?)
}

/// What the key `code` with `flags` does; None when it is not one here.
pub(super) fn focus_key(code: u32, flags: u16) -> Option<FocusKey> {
    let n = walk(HomeState::load().nav, shown()).count();
    let at = focus_at().filter(|&i| i < n);
    let back = code == KEY_UP || (code == KEY_TAB && flags & MOD_SHIFT != 0);
    let next = match code {
        KEY_ENTER => return focused().map(FocusKey::Act),
        KEY_DOWN | KEY_UP | KEY_TAB if back => at.map_or(n - 1, |i| (i + n - 1) % n),
        KEY_DOWN | KEY_TAB => at.map_or(0, |i| (i + 1) % n),
        _ => return None,
    };
    set_focus_at(Some(next));
    Some(FocusKey::Moved)
}
