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

//! The menus and the power-off prompt of the desktop drawn on the host at
//! the canvas of each panel. SETUP_GOLDEN=update refreshes the comparison frames: the
//! golden check is the one of setup_screen_proofs, mounted as it is.

// The frames here are of the desktop with no dock (Cargo.toml).
#![cfg(not(feature = "desktop-dock"))]

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod desktop;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
