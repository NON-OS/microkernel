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
//! The ink of the duration beside a command block.
//! The three dark fixed themes: NONOS Docs, Dracula and Nord, as published
//! (named).

use super::super::fields::Theme;

/// NONOS Docs.
pub const DOCS: Theme = Theme {
    background: 0xFF0B1319,
    foreground: 0xFFE4ECF5,
    title: 0xFFE4ECF5,
    muted: 0xFF9BB0C7,
    disabled: 0xFF3C4C60,
    header_bg: 0xFF08111D,
    tabbar_bg: 0xFF08111D,
    tab_active_bg: 0xFF060C15,
    tab_inactive_bg: 0xFF0E1B2C,
    folder: 0xFF17BED9,
    gutter_bg: 0xFF060C15,
    gutter_fg: 0xFF456079,
    gutter_cur: 0xFFE4ECF5,
    line: 0xFF1C2F47,
    accent: 0xFF35C4E2,
    caret: 0xFF35C4E2,
    current_line: 0xFF0B1524,
    selection: 0xFF0C4C5D,
    syn_keyword: 0xFFC678DD,
    syn_string: 0xFF98C379,
    syn_comment: 0xFF5C6370,
    syn_number: 0xFFD19A66,
    syn_type: 0xFFE5C07B,
    syn_function: 0xFF61AFEF,
};

/// Dracula.
pub const DRACULA: Theme = Theme {
    background: 0xFF282A36,
    foreground: 0xFFF8F8F2,
    title: 0xFFF8F8F2,
    muted: 0xFF6272A4,
    disabled: 0xFF3B4358,
    header_bg: 0xFF21222C,
    tabbar_bg: 0xFF21222C,
    tab_active_bg: 0xFF282A36,
    tab_inactive_bg: 0xFF21222C,
    folder: 0xFFBD93F9,
    gutter_bg: 0xFF282A36,
    gutter_fg: 0xFF6272A4,
    gutter_cur: 0xFFF8F8F2,
    line: 0xFF44475A,
    accent: 0xFFBD93F9,
    caret: 0xFFF8F8F0,
    current_line: 0xFF44475A,
    selection: 0xFF44475A,
    syn_keyword: 0xFFFF79C6,
    syn_string: 0xFFF1FA8C,
    syn_comment: 0xFF6272A4,
    syn_number: 0xFFBD93F9,
    syn_type: 0xFF8BE9FD,
    syn_function: 0xFF50FA7B,
};

/// Nord.
pub const NORD: Theme = Theme {
    background: 0xFF2E3440,
    foreground: 0xFFD8DEE9,
    title: 0xFFECEFF4,
    muted: 0xFF616E88,
    disabled: 0xFF3B4657,
    header_bg: 0xFF2E3440,
    tabbar_bg: 0xFF2E3440,
    tab_active_bg: 0xFF3B4252,
    tab_inactive_bg: 0xFF2E3440,
    folder: 0xFF88C0D0,
    gutter_bg: 0xFF2E3440,
    gutter_fg: 0xFF4C566A,
    gutter_cur: 0xFFD8DEE9,
    line: 0xFF434C5E,
    accent: 0xFF88C0D0,
    caret: 0xFFD8DEE9,
    current_line: 0xFF3B4252,
    selection: 0xFF434C5E,
    syn_keyword: 0xFF81A1C1,
    syn_string: 0xFFA3BE8C,
    syn_comment: 0xFF616E88,
    syn_number: 0xFFB48EAD,
    syn_type: 0xFF8FBCBB,
    syn_function: 0xFF88C0D0,
};
