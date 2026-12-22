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

//! Seeded hostile NCMP request bodies against every decoder the
//! compositor reads a request with.

mod any_request_tests;
mod clip_tests;
mod frame_tests;
mod hostile;
mod ops;
mod ops_cursor;
mod ops_other;
mod ops_scene;
pub(crate) mod rng;
mod sweep_tests;
