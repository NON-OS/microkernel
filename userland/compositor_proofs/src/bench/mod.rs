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

//! The frame-trace harness: the compositor's compose path timed on the host
//! over scripted scenes. Run it with
//! `cargo run --release --example frame_trace`.

pub mod clock;
pub mod desk;
pub mod five;
pub mod kernel;
pub mod many;
pub mod no_gpu;
pub mod reference;
pub mod run;
pub mod scenes;
