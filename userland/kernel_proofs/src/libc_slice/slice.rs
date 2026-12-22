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
//! The files as libc holds them.

#[path = "../../../libc/src/slice/broker.rs"]
pub mod broker;
#[path = "../../../libc/src/slice/broker_hv.rs"]
pub mod broker_hv;
#[path = "../../../libc/src/slice/bytes.rs"]
pub mod bytes;
#[path = "../../../libc/src/slice/debug_held.rs"]
pub mod debug_held;
#[path = "../../../libc/src/slice/display.rs"]
pub mod display;
#[path = "../../../libc/src/slice/into.rs"]
pub mod into;
#[path = "../../../libc/src/slice/kept_roots.rs"]
pub mod kept_roots;
#[path = "../../../libc/src/slice/out.rs"]
pub mod out;
#[path = "../../../libc/src/slice/service.rs"]
pub mod service;
#[path = "../../../libc/src/slice/spawn.rs"]
pub mod spawn;
#[path = "../../../libc/src/slice/spawn_release.rs"]
pub mod spawn_release;
#[path = "../../../libc/src/slice/start_header.rs"]
pub mod start_header;
#[path = "../../../libc/src/slice/surface.rs"]
pub mod surface;
