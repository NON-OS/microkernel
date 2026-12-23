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
#![cfg(test)]

mod bg_shadow_tests;
mod bg_slash_tests;
mod color_bad_tests;
mod color_space_tests;
mod font_face_tests;
mod font_src_tests;
mod image_scale_tests;
mod image_tests;
mod image_wide_tests;
mod inline_sheet_tests;
mod jpeg_scale_tests;
mod jpeg_tests;
mod kern_tests;
mod sfnt_bound_tests;
mod shadow_value_tests;
mod sheet_tests;
mod store_hint_tests;
mod store_near_tests;
mod store_share_tests;
mod store_tests;
mod svg_box_tests;
mod svg_paint_tests;
mod svg_ref_tests;
mod weight_tests;
mod woff2_bad_tests;
mod woff2_tests;
mod woff_overlap_tests;

#[path = "../dib_tests.rs"]
mod dib;
