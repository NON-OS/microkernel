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
//! The frames of the city: replayed logs drawn through nonos_city, written as
//! pictures when DEMO_SHOTS names a directory (`png`).

extern crate alloc;

mod ascii;
mod ascii_over;
mod bloom_row;
mod blueprint;
mod bounds;
mod egress;
mod grade;
mod layer_part;
mod lit_cache;
mod look_switch;
mod neon;
#[path = "../../../demo_screen_proofs/tests/screens/png.rs"]
mod png;
mod present;
mod recorder;
mod replay;
mod samples;
mod samples_landmarks;
mod scene;
mod shots;
mod spread;
mod tower_kept;
mod trace;
