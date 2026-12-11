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

//! The computed style of an element and the types it holds, from the
//! cascade to layout and paint.

mod shadow;
pub use shadow::{Shadow, ShadowLayer, MAX_SHADOWS};
mod bg_layer;
mod bg_tile_rect;
mod object_fit;
mod table_style;

pub use bg_layer::{BgLayer, BgLen, BgSize};
pub use object_fit::ObjectFit;

pub use table_style::TableStyle;

pub const DEFAULT_FG: u32 = 0xFF1A_1A1A;
pub const DEFAULT_FONT_PX: u32 = 16;

mod inherit;
mod kinds;
mod place;
mod root;

pub use kinds::{Align, Justify, Overflow, Size, TextAlign, TextTransform, WhiteSpace};
pub use place::{AutoRepeat, Clear, Float, GridTrack, Position, MAX_GRID_COLS, MAX_GRID_ROWS};

/* Inherited fields: color, bold, font_size_px, text_align, line_height_px.
 * Everything else is per-element; the cascade walk starts each element from
 * root() and copies only the inherited fields across. */
#[derive(Clone, Copy)]
pub struct Computed {
    pub display_none: bool,
    pub color: u32,
    pub bg: u32,
    pub bold: bool,
    pub mono: bool,
    pub font_size_px: u32,
    /* The same size unrounded, and that of the parent, which em and % in
     * a font-size resolve against; inherited. */
    pub font_px: f32,
    pub em_parent: f32,
    /* font-style italic or oblique: text draws slanted; inherited. */
    pub italic: bool,
    pub text_align: TextAlign,
    pub white_space: WhiteSpace,
    pub object_fit: ObjectFit,
    pub text_transform: TextTransform,
    /* Family key of the custom face this text draws in, 0 for the built-in
     * face; the fonts registry maps keys to loaded faces. */
    pub font_key: u32,
    /* Text draws in a webfont icon family (Material Icons/Symbols, Font
     * Awesome) whose face is not loaded. Ligature names like "arrow_forward"
     * are mapped to a Unicode glyph so the icon reads as a symbol, not a word. */
    pub icon_font: bool,
    pub bg_layer: BgLayer,
    /* Element opacity 0..255; multiplies down the subtree at layout. */
    pub opacity: u8,
    /* visibility: hidden or collapse on this element. Its box keeps its
     * space and paints nothing, its subtree included (alpha); kept apart
     * from opacity so each reads as it was set. */
    pub hidden: bool,
    /* Extra advance in px between glyphs, letter-spacing; inherited, may be
     * negative for tightened headings. */
    pub letter_spacing: f32,
    pub underline: bool,
    /* 0 means unset: derive 1.3 * font size where a line height is needed. */
    pub line_height_px: u32,
    /* A unitless line-height: this multiple of the font size of the element,
     * inherited as the number, not the px it gave the parent. 0 when unset. */
    pub line_ratio: f32,
    pub margin_top: i32,
    pub margin_right: i32,
    pub margin_bottom: i32,
    pub margin_left: i32,
    /* The percentage part of each margin (top, right, bottom, left), per
     * mille of the width of the containing block, added to the px part at layout. */
    pub margin_pml: [i32; 4],
    pub pad_top: u32,
    pub pad_right: u32,
    pub pad_bottom: u32,
    pub pad_left: u32,
    pub border_top: u32,
    pub border_right: u32,
    pub border_bottom: u32,
    pub border_left: u32,
    /* 0 means unset: borders fall back to the text color. */
    pub border_color: u32,
    pub width: Size,
    pub max_width: Size,
    pub min_width: Size,
    pub height: Size,
    pub min_height: Size,
    pub max_height: Size,
    /* Set when both horizontal margins are auto: an in-flow block centres in
     * its available width. The per-side flags track partial declarations. */
    pub margin_auto_x: bool,
    pub margin_left_auto: bool,
    pub margin_right_auto: bool,
    /* box-sizing: border-box makes width/height span the border box; the
     * default content-box adds padding and border on top. */
    pub border_box: bool,
    pub is_block: bool,
    pub is_flex: bool,
    pub is_inline_block: bool,
    /* Table roles, set from the tag as a user-agent default or `display: table*`.
     * A table box lays its rows and cells into a shared column grid. */
    pub is_table: bool,
    pub is_table_row: bool,
    pub is_table_cell: bool,
    pub flex_wrap: bool,
    pub flex_col: bool,
    pub justify: Justify,
    pub align: Align,
    /* The space between rows (row-gap) and between columns (column-gap) of
     * a grid, and between flex lines and flex items. */
    pub row_gap: u32,
    pub column_gap: u32,
    /* justify-items, and the justify-self and align-self of this item; None is
     * normal or auto, which a grid item takes as stretch and a flex item as
     * the align-items of its container. */
    pub justify_items: Option<Align>,
    pub justify_self: Option<Align>,
    pub align_self: Option<Align>,
    /* flex-grow and flex-shrink in hundredths, so 0.5 keeps its weight. */
    pub flex_grow: u32,
    pub flex_shrink: u32,
    /* flex-basis: the main-size base before grow/shrink. Auto means size to
     * content or the width property, as CSS specifies. */
    pub flex_basis: Size,
    pub position: Position,
    /* float takes the box to one side and flows following content around it;
     * clear drops a box below the floats named by it. */
    pub float: Float,
    pub clear: Clear,
    /* position: fixed is laid out like absolute but painted without the
     * scroll offset, so it pins to the viewport. */
    pub is_fixed: bool,
    /* position: sticky flows normally and clamps against the viewport top
     * once scrolled past its threshold. */
    pub is_sticky: bool,
    pub top: Size,
    pub right: Size,
    pub bottom: Size,
    pub left: Size,
    /* overflow-x and overflow-y; hidden and clip cut the content off at
     * the padding box, auto and scroll only horizontally here. */
    pub overflow_x: Overflow,
    pub overflow_y: Overflow,
    pub z: i32,
    /* border-radius per corner: top-left, top-right, bottom-right,
     * bottom-left; a percentage resolves against the box at layout. */
    pub radius: [Size; 4],
    /* aspect-ratio as width / height; None is auto. */
    pub aspect: Option<f32>,
    /* transform, transform-origin and clip-path, applied after layout. */
    pub fx: crate::browser::layout::boxmodel::Fx,
    pub shadow: Option<Shadow>,
    pub is_grid: bool,
    /* display: contents drops the box and promotes the children. */
    pub is_contents: bool,
    pub grid_cols: [GridTrack; MAX_GRID_COLS],
    pub grid_col_n: u8,
    /* Set when the template is a single repeat(auto-fill | auto-fit, track);
     * grid_cols then holds that one track and grid_auto_min its floor. */
    pub grid_auto: Option<AutoRepeat>,
    pub grid_auto_min: GridTrack,
    /* grid-template-rows, and the size of the implicit rows and columns
     * that grid-auto-rows and grid-auto-columns give. */
    pub grid_rows: [GridTrack; MAX_GRID_ROWS],
    pub grid_row_n: u8,
    pub grid_auto_rows: GridTrack,
    pub grid_auto_cols: GridTrack,
    /* grid-auto-flow: column fills columns first; dense backfills holes. */
    pub grid_flow_col: bool,
    pub grid_dense: bool,
    /* list-style-type: none suppresses the marker on li boxes; inherited. */
    pub list_none: bool,
    /* direction: rtl, from the property or a dir attribute; inherited. */
    pub rtl: bool,
    /* The properties and attributes of the table model. */
    pub table: TableStyle,
}
