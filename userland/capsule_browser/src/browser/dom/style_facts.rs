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

//! What a script `getComputedStyle` answers: the result of the cascade
//! for each node, kept from the last layout as `rects` are.
//!
//! It answered an empty string for every property, so code that asks
//! whether a menu is shown (`display`), how tall a panel is, or what colour
//! a theme set took the wrong branch on every page. The common properties
//! now come from the cascade the page is drawn with and the boxes it was
//! laid out in. A property not kept here answers what the element
//! style attribute gives, else empty (qjs_bridge::computed).

mod names;
mod used;
mod value;

/// How the layout treats the box, as `display` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Display {
    None,
    Inline,
    Block,
    InlineBlock,
    Flex,
    InlineFlex,
    Grid,
    InlineGrid,
    Table,
    TableRow,
    TableCell,
    Contents,
}

/// `position`, with fixed and sticky told apart from absolute and static.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pos {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

/// The cascade result of one node, the part a script can ask for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts {
    pub display: Display,
    /// visibility: hidden or collapse on this element.
    pub hidden: bool,
    pub position: Pos,
    /// ARGB.
    pub color: u32,
    /// ARGB, 0 for transparent.
    pub bg: u32,
    pub font_px: f32,
    pub bold: bool,
    pub italic: bool,
    /// 0 to 255.
    pub opacity: u8,
    /// Top, right, bottom, left: margins in pixels, plus the per-mille of
    /// the containing block width a percentage adds.
    pub margin: [i32; 4],
    pub margin_pml: [i32; 4],
    /// margin-left and margin-right were auto.
    pub margin_auto: [bool; 2],
    pub pad: [u32; 4],
    pub border: [u32; 4],
    /// box-sizing: border-box, so width and height read the border box.
    pub border_box: bool,
}

impl Facts {
    /// What a node with no style of its own reads.
    pub const NONE: Facts = Facts {
        display: Display::Inline,
        hidden: false,
        position: Pos::Static,
        color: 0xFF00_0000,
        bg: 0,
        font_px: 16.0,
        bold: false,
        italic: false,
        opacity: 255,
        margin: [0; 4],
        margin_pml: [0; 4],
        margin_auto: [false; 2],
        pad: [0; 4],
        border: [0; 4],
        border_box: false,
    };
}
