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

extern crate alloc;

use alloc::{string::String, vec::Vec};

use nonos_toolkit::widgets::SectionHeader;

use super::layout::{metrics, px};
use super::screen::Screen;

// A section label is shorter than a navigable row. Groups are parted either by
// a bare gap or by a hairline that claims a band of its own.
const LABEL_H: u32 = 26;
pub const SEC_GAP: u32 = 14;
const RULE_H: u32 = 19;

// Downloads is a directory rather than a surface, so its row navigates Browse.
pub const DOWNLOADS: &str = "/downloads/";

// Fixed quick-access locations. `(display, path)`; paths match how the vfs
// reports directory prefixes.
pub const PLACES: [(&str, &str); 3] =
    [("Root", "/"), ("Documents", "/docs/"), ("Capsules", "/capsules/")];

// Card band: the plate itself, then the gap holding it clear of the window foot.
pub const CARD_H: u32 = 88;
pub const CARD_FOOT: u32 = 16;

/// Where a sidebar row navigates: a top-level surface, or a directory that the
/// Browse surface opens.
#[derive(Clone)]
pub enum SideHit {
    Screen(Screen),
    Path(String),
    /// The stick card: eject the plugged-in stick.
    Eject,
}

/// What a laid-out line is, so the painter can pick its mark from the same list
/// the hit-test reads rather than inferring one from an empty label.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideKind {
    Label,
    Rule,
    Nav,
    Storage,
    /// The plugged-in stick, stacked on the drive card.
    Stick,
}

/// One laid-out sidebar line. A section label and a rule carry no `hit` and are
/// inert; `h` is the band the line owns, which a click is tested against.
pub struct SideRow {
    pub y: u32,
    pub h: u32,
    pub label: String,
    pub kind: SideKind,
    pub hit: Option<SideHit>,
}

/// The fixed navigation block, in drawn order.
pub const NAV: [(&str, Screen); 3] =
    [("Home", Screen::Home), ("Recents", Screen::Recents), ("Tags", Screen::Tags)];

/// Accumulates rows against a running y, so a section only ever states its own
/// contents and never its offset.
pub struct Rows {
    pub rows: Vec<SideRow>,
    pub y: u32,
}

impl Rows {
    /// A group's label, its band grown to hold the header the chosen text
    /// size draws, so the row under it starts below it.
    pub fn label(&mut self, text: &str) {
        let drawn = SectionHeader::new(text).size().1;
        self.push(px(LABEL_H).max(drawn + px(4)), String::from(text), SideKind::Label, None);
    }

    /// The hairline between two groups. It owns its band so the rule is drawn at
    /// the middle of a stated height rather than floating in a bare gap.
    pub fn rule(&mut self) {
        self.push(px(RULE_H), String::new(), SideKind::Rule, None);
    }

    pub fn row(&mut self, label: String, hit: SideHit) {
        self.push(metrics().side_row_h, label, SideKind::Nav, Some(hit));
    }

    /// Places a line at an explicit `y` without advancing the running cursor,
    /// for the card pinned to the foot instead of stacked with the groups.
    pub fn pinned(&mut self, y: u32, h: u32, kind: SideKind, hit: Option<SideHit>) {
        self.rows.push(SideRow { y, h, label: String::new(), kind, hit });
    }

    fn push(&mut self, h: u32, label: String, kind: SideKind, hit: Option<SideHit>) {
        self.rows.push(SideRow { y: self.y, h, label, kind, hit });
        self.y += h;
    }
}
