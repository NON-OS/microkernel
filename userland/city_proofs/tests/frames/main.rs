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

// The City looks and the grade over them, as the City lays them out.
#[path = "../../../capsule_city/src/city"]
mod city {
    pub mod deco;
    pub mod grade;
    pub mod heap_say;
    pub mod log_room;
    pub mod looks;
    mod looks_neon;
}

mod ascii;
mod ascii_cells;
mod ascii_over;
mod bloom_row;
mod blueprint;
mod bounds;
mod box_blur;
mod budget;
mod busy_view;
mod counted;
mod drone_glow;
mod egress;
mod flicker_beat;
mod grade;
mod grade_same;
mod heap_4k;
mod heap_hour;
mod heap_say;
mod heap_week;
mod in_sight;
mod layer_part;
mod lit_cache;
mod lit_depths;
mod look_switch;
mod low_heap;
mod motion_heap;
mod motion_off;
mod neon;
mod neon_grade;
mod neon_hash;
#[path = "../../../demo_screen_proofs/tests/screens/png.rs"]
mod png;
mod present;
mod recorder;
mod replay;
mod samples;
mod samples_landmarks;
mod scene;
mod sea_kept;
mod shots;
mod small_window;
mod spread;
mod tower_kept;
mod trace;
mod trace_4k;
mod trail_half;
