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

//! Fixed sizes shared by every widget, in logical pixels.

use super::spacing::SpacingScale;

/// The spacing every widget uses: the first five steps of the one scale,
/// `spacing::SPACE`, so no spacing number is written twice.
pub const SPACE: SpacingScale = SpacingScale::STEPS;
/// Corner radius of buttons and fields.
pub const CONTROL_RADIUS: u32 = 8;
/// Corner radius of cards. The window frame uses 12 as well.
/// The radius of a pill is half its height and has no constant.
pub const CARD_RADIUS: u32 = 12;
/// Height of a list row.
pub const ROW_H: u32 = 44;
/// Height of a list row with a note line.
pub const ROW_NOTE_H: u32 = 66;
/// Side of the square the disclosure chevron of a row is drawn in.
pub const CHEVRON: u32 = 8;
/// Height of the head of a card when it holds only a title.
pub const CARD_HEAD_H: u32 = 48;
/// Height of the head of a card when a note sits under the title.
pub const CARD_HEAD_NOTE_H: u32 = 74;
/// Gap between a title and the note line stacked under it.
pub const LINE_GAP: u32 = 2;
/// Height of the navigation bar.
pub const NAV_H: u32 = 38;
/// Side of the square the icon of a navigation item is drawn in.
pub const ICON: u32 = 18;
/// Height of a field or button.
pub const CONTROL_H: u32 = 36;
/// Preferred width of a one-line text or search field.
pub const FIELD_W: u32 = 236;
/// Side of the square the icon of a field is drawn in.
pub const FIELD_ICON: u32 = 14;
/// Height of a tab strip.
pub const TABS_H: u32 = 32;
/// Height of a pill.
pub const PILL_H: u32 = 26;
/// Space between the edge of a pill and what it holds, each side.
pub const PILL_PAD: u32 = 11;
/// Widest the box of a tooltip grows unless it asks for more with
/// `Tooltip::max_width`. A longer text is cut with `…` to fit.
pub const TOOLTIP_MAX_W: u32 = 320;
/// Widest the panel of a toast grows unless it asks for more with
/// `Toast::max_width`. A longer text wraps to a second line.
pub const TOAST_W: u32 = 360;
/// Most lines the text of a toast takes unless it asks for more with
/// `Toast::text_lines`. The last is cut with `…` when more would follow.
pub const TOAST_LINES: u32 = 2;
/// Height of the row of a menu. The row of a separator is `SPACE.sm` tall.
pub const MENU_ROW_H: u32 = 32;
/// Widest a menu grows. A longer label or shortcut is cut with `…` to fit.
pub const MENU_MAX_W: u32 = 320;
/// Widest the panel of a dialog grows. A longer body wraps to more lines.
pub const DIALOG_W: u32 = 440;
/// Most lines the body of a dialog takes unless it asks for more with
/// `Dialog::body_lines`. The last is cut with `…` when more would follow.
pub const DIALOG_LINES: u32 = 5;
/// Height of the header of a table and of each of its rows.
pub const TABLE_ROW_H: u32 = 32;
/// Width the shared column of a table is measured at for its preferred size.
/// Drawn, it takes its share of what the fixed columns leave.
pub const TABLE_COL_MIN: u32 = 80;
/// Width of the chevron the header of a sorted column shows its order with.
pub const SORT_MARK: u32 = 8;
/// Diameter of the status dot of a pill.
pub const DOT: u32 = 7;
/// Width of a switch.
pub const SWITCH_W: u32 = 42;
/// Height of a switch.
pub const SWITCH_H: u32 = 24;
/// Gap between a switch track and its knob.
pub const KNOB_INSET: u32 = 2;
/// Side of the box of a checkbox and of the ring of a radio.
pub const CHECK: u32 = 20;
/// The corner of the box of a checkbox: a quarter of its side, so it reads as a
/// square beside the ring of a radio.
pub const CHECK_RADIUS: u32 = 5;
/// Stroke of the tick of a checkbox, at a box `CHECK` wide.
pub const TICK: u32 = 2;
/// Diameter of the dot of a radio, at a ring `CHECK` wide.
pub const RADIO_DOT: u32 = 8;
/// Preferred width of a slider.
pub const SLIDER_W: u32 = 150;
/// Height of the track of a slider.
pub const TRACK_H: u32 = 4;
/// Radius of the knob of a slider.
pub const KNOB_R: u32 = 7;
/// Height of a progress bar.
pub const PROGRESS_H: u32 = 6;
/// Width of a scroll bar.
pub const SCROLL_W: u32 = 4;
/// Length of the shortest scroll thumb.
pub const SCROLL_MIN: u32 = 18;
