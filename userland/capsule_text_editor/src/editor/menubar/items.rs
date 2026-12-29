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

//! What a menu row does when it is chosen. Every row is wired: one the capsule
//! cannot perform is left out of the tables rather than drawn as a dead row.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};
use nonos_toolkit::widgets::Item;

use super::tables;

#[derive(Clone, Copy, PartialEq)]
pub(in crate::editor) enum MenuCmd {
    Ctrl(u32, bool),
    NewTab,
    CloseTab,
    ToggleSidebar,
    Info(usize),
    PageBreak,
    Special,
    WordCount,
    Table(u8),
    /// Insert > Link (false) or Insert > Image (true), as Markdown.
    Markup(bool),
    /// View > Toggle Theme: the same cycle as the Ctrl+K T chord.
    Theme,
    /// File > Save and Keep: saved, then Files is asked to keep it.
    SaveKeep,
}

/// Whether this start keeps what the person asks to keep, as the kernel
/// said once the window was up; shut until it has said.
static KEEPS: AtomicBool = AtomicBool::new(false);

pub(in crate::editor) fn set_keeps(keeps: bool) {
    KEEPS.store(keeps, Ordering::Relaxed);
}

pub(in crate::editor) fn keeps() -> bool {
    KEEPS.load(Ordering::Relaxed)
}

/// The words beside Save and Keep on a start that keeps nothing.
pub(in crate::editor) const SHUT_WHY: &str = "nothing kept";

pub(in crate::editor) type MenuRow = (Item<'static>, MenuCmd);

pub(in crate::editor) const TITLES: [&str; 8] =
    ["File", "Edit", "View", "Insert", "Format", "Tools", "Table", "Help"];

pub(in crate::editor) fn rows(title: usize) -> &'static [MenuRow] {
    match title {
        0 => &tables::FILE,
        1 => &tables::EDIT,
        2 => &tables::VIEW,
        3 => &tables::INSERT,
        4 => &tables::FORMAT,
        5 => &tables::TOOLS,
        6 => &tables::TABLE,
        7 => &tables::HELP,
        _ => &[],
    }
}

/// Title `title`'s rows as menu items, in the order the dispatcher switches on.
pub(in crate::editor) fn items(title: usize) -> Vec<Item<'static>> {
    let shut = |&(item, cmd): &MenuRow| match cmd {
        MenuCmd::SaveKeep if !keeps() => item.disabled().shortcut(SHUT_WHY),
        _ => item,
    };
    rows(title).iter().map(shut).collect()
}
