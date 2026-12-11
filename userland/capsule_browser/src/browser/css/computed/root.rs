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

//! The style of the root element: the initial value of every property.

use super::*;

impl Computed {
    pub fn root() -> Self {
        Computed {
            display_none: false,
            color: DEFAULT_FG,
            bg: 0,
            bold: false,
            mono: false,
            font_size_px: DEFAULT_FONT_PX,
            font_px: DEFAULT_FONT_PX as f32,
            em_parent: DEFAULT_FONT_PX as f32,
            italic: false,
            text_align: TextAlign::Start,
            white_space: WhiteSpace::Normal,
            object_fit: ObjectFit::CONTAIN,
            text_transform: TextTransform::None,
            font_key: 0,
            icon_font: false,
            bg_layer: BgLayer::INITIAL,
            opacity: 255,
            hidden: false,
            letter_spacing: 0.0,
            underline: false,
            line_height_px: 0,
            line_ratio: 0.0,
            margin_top: 0,
            margin_right: 0,
            margin_bottom: 0,
            margin_left: 0,
            margin_pml: [0; 4],
            pad_top: 0,
            pad_right: 0,
            pad_bottom: 0,
            pad_left: 0,
            border_top: 0,
            border_right: 0,
            border_bottom: 0,
            border_left: 0,
            border_color: 0,
            width: Size::Auto,
            max_width: Size::Auto,
            min_width: Size::Auto,
            height: Size::Auto,
            min_height: Size::Auto,
            max_height: Size::Auto,
            margin_auto_x: false,
            margin_left_auto: false,
            margin_right_auto: false,
            border_box: false,
            is_block: false,
            is_flex: false,
            is_inline_block: false,
            is_table: false,
            is_table_row: false,
            is_table_cell: false,
            flex_wrap: false,
            flex_col: false,
            justify: Justify::Start,
            align: Align::Stretch,
            row_gap: 0,
            column_gap: 0,
            justify_items: None,
            justify_self: None,
            align_self: None,
            flex_grow: 0,
            flex_shrink: 100,
            flex_basis: Size::Auto,
            position: Position::Static,
            float: Float::None,
            clear: Clear::None,
            is_fixed: false,
            is_sticky: false,
            top: Size::Auto,
            right: Size::Auto,
            bottom: Size::Auto,
            left: Size::Auto,
            overflow_x: Overflow::Visible,
            overflow_y: Overflow::Visible,
            z: 0,
            radius: [Size::Px(0); 4],
            aspect: None,
            fx: crate::browser::layout::boxmodel::Fx::NONE,
            shadow: None,
            is_grid: false,
            is_contents: false,
            grid_cols: [GridTrack::Auto; MAX_GRID_COLS],
            grid_col_n: 0,
            grid_auto: None,
            grid_auto_min: GridTrack::Px(0),
            grid_rows: [GridTrack::Auto; MAX_GRID_ROWS],
            grid_row_n: 0,
            grid_auto_rows: GridTrack::Auto,
            grid_auto_cols: GridTrack::Auto,
            grid_flow_col: false,
            grid_dense: false,
            list_none: false,
            rtl: false,
            table: TableStyle::INITIAL,
        }
    }
}
