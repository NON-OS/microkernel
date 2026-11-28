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

//! The titles' padding and the inset of an open title's highlight.

use crate::render::ui_font::px;

const PAD_X_LOGICAL: u32 = 10;
const INSET_LOGICAL: u32 = 4;

pub(super) fn pad_x() -> u32 {
    px(PAD_X_LOGICAL)
}

pub(super) fn inset() -> u32 {
    px(INSET_LOGICAL)
}
