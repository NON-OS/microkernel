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

//! The engine under the boot screens: the models of the menu, the checks,
//! a refusal and kernel setup, filled from real loader state, and what
//! turns them into pixels and into lines. Everything here is pure: no
//! firmware call, no global state, so the host proofs mount it as it is
//! (boot_proofs/src/lib.rs).

pub mod canvas;
pub mod face;
pub mod fill;
pub mod model;
pub mod nxa;
pub mod scene;
pub mod screen;
pub mod setup;
pub mod text;
pub mod widget;
