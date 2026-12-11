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

//! The keyword and length types a computed style holds for sizing, text
//! and box alignment.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Auto,
    Px(u32),
    Pct(u16),
    /* calc(): fixed pixels plus per-mille of the containing base, either
     * part possibly negative. */
    Calc(i32, i32),
    /* min()/max()/clamp() with a percentage argument, decided at layout. */
    Math(super::super::calc::MathSize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WhiteSpace {
    /* Collapse runs of whitespace and wrap at the content edge. */
    Normal,
    /* Preserve spaces and newlines; wrap only at a newline. */
    Pre,
    /* Collapse whitespace but never wrap. */
    Nowrap,
    /* Preserve spaces and newlines, and wrap at spaces as normal text does
     * (pre-wrap and break-spaces). */
    PreWrap,
    /* Collapse spaces but keep every newline as a line break. */
    PreLine,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
    /* The logical edges: left and right in left-to-right text, the other
     * way round when the direction is rtl. start is the initial value. */
    Start,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextTransform {
    None,
    Upper,
    Lower,
    Capitalize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    Start,
    Center,
    End,
    Between,
    Around,
    /* space-evenly: equal space before, between and after the items. */
    Evenly,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
    Clip,
    Auto,
    Scroll,
}
