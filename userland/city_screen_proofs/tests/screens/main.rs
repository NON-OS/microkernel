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

//! The proof panel and the views of the City drawn on the host at the canvas of each
//! panel. SETUP_GOLDEN=update refreshes the comparison frames: the golden
//! check is the one of setup_screen_proofs, mounted as it is.

extern crate alloc;

// The HUD as city_proofs mounts it from capsule_city. Public, as its own
// re-exports are, of which these frames use a part.
#[path = "../../../city_proofs/tests/hud/city/mod.rs"]
pub mod city;
#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod frames;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
mod proofs;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
mod views;
