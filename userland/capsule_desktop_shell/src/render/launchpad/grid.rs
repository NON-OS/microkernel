// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Grid geometry for the Launchpad: a centred, row-major grid holding every
//! desktop app, then every installed tool, then every capsule-store app.

use crate::render::ui_font;

const CELL_W_LOGICAL: u32 = 120;
const SEARCH_W_LOGICAL: u32 = 360;
const DOTS_BAND_LOGICAL: u32 = 44;

pub(super) fn tile() -> u32 {
    ui_font::launchpad_tile().0
}

pub(super) fn cell_w() -> u32 {
    ui_font::px(CELL_W_LOGICAL)
}

pub(super) fn cell_h() -> u32 {
    ui_font::launchpad_cell_h()
}

pub(super) fn title_y() -> u32 {
    ui_font::launchpad_title_y()
}

pub(super) fn search_y() -> u32 {
    ui_font::launchpad_search_y()
}

pub(super) fn search_w() -> u32 {
    ui_font::px(SEARCH_W_LOGICAL)
}

pub(super) fn search_h() -> u32 {
    ui_font::launchpad_search_h()
}

pub(super) fn grid_top() -> u32 {
    ui_font::launchpad_grid_top()
}

pub(super) fn dots_band() -> u32 {
    ui_font::px(DOTS_BAND_LOGICAL)
}
