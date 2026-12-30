// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Draw the shipping setup screens at supported reference resolutions.
//! SETUP_GOLDEN=update refreshes the comparison frames.

mod bar;
mod bounds;
mod cases;
mod contrast;
#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod filled;
mod golden;
mod halve;
mod keeping;
mod keyless;
mod late;
mod lock_line;
mod no_wifi;
mod picture;
mod png;
mod presses;
mod previews;
mod qwen;
mod review;
mod route_reach;
mod shot;
mod shown;
mod stale;
mod state;
mod steps;
mod type_fit;
mod wide;
mod wiped;
