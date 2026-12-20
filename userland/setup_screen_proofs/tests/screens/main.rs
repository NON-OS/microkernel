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

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod golden;
mod png;
mod qwen;
mod review;
mod shot;
mod state;
mod steps;
