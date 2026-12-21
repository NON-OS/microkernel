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
//! The light fixed theme, as published (named).

use super::super::fields::Theme;

/// Light.
pub const LIGHT: Theme = Theme {
    background: 0xFFFAFAFA,
    foreground: 0xFF383A42,
    title: 0xFF202020,
    muted: 0xFF808080,
    disabled: 0xFFB8B8B8,
    header_bg: 0xFFEAEAEB,
    tabbar_bg: 0xFFEAEAEB,
    tab_active_bg: 0xFFFAFAFA,
    tab_inactive_bg: 0xFFECECEC,
    folder: 0xFF4078F2,
    gutter_bg: 0xFFFAFAFA,
    gutter_fg: 0xFFB0B0B0,
    gutter_cur: 0xFF383A42,
    line: 0xFFD0D0D0,
    accent: 0xFF4078F2,
    caret: 0xFF526EFF,
    current_line: 0xFFF0F0F0,
    selection: 0xFFCFD8E6,
    syn_keyword: 0xFFA626A4,
    syn_string: 0xFF50A14F,
    syn_comment: 0xFFA0A1A7,
    syn_number: 0xFF986801,
    syn_type: 0xFFC18401,
    syn_function: 0xFF4078F2,
};
