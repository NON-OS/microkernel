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

use alloc::vec::Vec;

use nonos_toolkit::design::size::NAV_H;

use super::group_rows;
use super::rect::Rect;
use super::settings_cells::{body_band, px};
use super::sidebar_parts::section;
pub use super::sidebar_parts::{brand, dividers, groups_head};

pub(super) const GAP: u32 = 2;
pub(super) const PAD: u32 = 12;
pub(super) const BRAND_H: u32 = 64;
pub(super) const DIVIDER: u32 = 17;

/// What a sidebar row stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Start,
    Tabs,
    Bookmarks,
    Reader,
    Downloads,
    History,
    Settings,
    AllTabs,
    Group(usize),
    NewGroup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub rect: Rect,
    pub kind: RowKind,
}

pub const ROWS: usize = 7;
pub(super) const UPPER: [RowKind; 2] = [RowKind::Start, RowKind::Tabs];
pub(super) const LOWER: [RowKind; 4] =
    [RowKind::Bookmarks, RowKind::Reader, RowKind::Downloads, RowKind::History];

/// The height of a row: those of a `NavItem`, at the display scale, grown to hold its
/// label at the chosen text size.
pub fn row_h() -> i32 {
    body_band(NAV_H, 8)
}

fn row(rail: bool, side: Rect, y: i32, kind: RowKind) -> Row {
    let (h, sq, pad) = (row_h(), row_h().min(side.w), px(PAD));
    let rect = match rail {
        true => Rect::new(side.x + (side.w - sq) / 2, y, sq, sq),
        false => Rect::new(side.x + pad, y, (side.w - 2 * pad).max(0), h),
    };
    Row { rect, kind }
}

/// Start and Tabs, the Tab Groups section in the full sidebar, a divider,
/// the four library rows, and Settings anchored to the bottom. A sidebar too
/// short to hold them all pushes Settings below the last library row rather
/// than over it. The rows of the section follow Settings in the list; a section
/// short of room lists only the first groups that fit.
pub fn rows(rail: bool, side: Rect, groups: usize) -> Vec<Row> {
    let (gap, pad, divider) = (px(GAP), px(PAD), px(DIVIDER));
    let step = row_h() + gap;
    let (gtop, shown) = section(rail, side, groups);
    let top = gtop - UPPER.len() as i32 * step;
    let lower_top = gtop + shown.map_or(0, group_rows::height) + divider;
    let mut out = Vec::with_capacity(ROWS + groups + 2);
    for (i, k) in UPPER.iter().enumerate() {
        out.push(row(rail, side, top + i as i32 * step, *k));
    }
    for (i, k) in LOWER.iter().enumerate() {
        out.push(row(rail, side, lower_top + i as i32 * step, *k));
    }
    let after = lower_top + LOWER.len() as i32 * step - gap + divider;
    out.push(row(rail, side, (side.bottom() - pad - row_h()).max(after), RowKind::Settings));
    if let Some(n) = shown {
        out.extend(group_rows::rows(side.x + pad, side.w - 2 * pad, gtop, n));
    }
    out
}
