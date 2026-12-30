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

//! Draw every screen of the installer as it ships and hold it to its place,
//! its colours and its goldens. SETUP_GOLDEN=update refreshes the goldens.

mod advice;
mod again;
mod amber;
mod bounds;
mod cases;
mod contrast;
#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod esc;
mod full_open;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/halve.rs"]
mod halve;
mod machine;
mod named;
mod opening;
mod own_name;
mod plans;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
mod power;
mod reasons;
mod removal;
mod restart;
mod said;
mod serial_lines;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
mod shots;
mod stick_words;
mod toolchains;
mod twins;
mod waits;
mod word;
