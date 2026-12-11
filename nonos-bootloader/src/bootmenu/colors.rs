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

//! Apply the selected boot menu palette to ink and redraws.

use crate::display::fx;
use crate::display::gop::{clear_screen, fill_rect};
use crate::display::ink::palette;
use crate::display::look::contrast;
use nonos_brand_spec::palette::high_contrast;

fn choose(normal: u32, high: u32) -> u32 {
    if contrast() {
        high
    } else {
        normal
    }
}

pub(super) fn text() -> u32 {
    choose(palette::TEXT, high_contrast::TEXT)
}

pub(super) fn secondary() -> u32 {
    choose(palette::TEXT_2, high_contrast::TEXT_2)
}

pub(super) fn muted() -> u32 {
    choose(palette::TEXT_3, high_contrast::TEXT_3)
}

pub(super) fn rule() -> u32 {
    choose(palette::BORDER, high_contrast::RULE)
}

pub(super) fn refused() -> u32 {
    choose(palette::BAD, high_contrast::BAD)
}

pub(super) fn warning() -> u32 {
    choose(palette::WARN, high_contrast::WARN)
}

pub(super) fn clear() {
    if contrast() {
        clear_screen(high_contrast::GROUND);
    } else {
        fx::fill_atmosphere();
    }
}

pub(super) fn clear_region(x: u32, y: u32, w: u32, h: u32) {
    if contrast() {
        fill_rect(x, y, w, h, high_contrast::GROUND);
    } else {
        fx::clear_region(x, y, w, h);
    }
}
