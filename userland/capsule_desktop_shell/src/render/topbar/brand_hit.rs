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

//! Hit test for the brand region: a click on the logo brings up the dock, or
//! with no dock brings the Terminal forward (server/terminal_reach.rs).

use super::metrics::brand_right;
use crate::render::layout::menubar_height;

pub fn brand_hit(px: u32, py: u32) -> bool {
    py < menubar_height() && px < brand_right()
}
