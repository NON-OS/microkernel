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
//! Safe forms of the wrappers that still take raw pointers, over borrowed
//! slices and plain-data outputs, for capsules to move to before those
//! wrappers become unsafe (docs/security/holes.md, H-57).

pub mod broker;
pub mod broker_hv;
pub mod bytes;
pub mod debug_held;
pub mod display;
pub mod into;
pub mod kept_roots;
pub mod out;
pub mod service;
pub mod spawn;
pub mod spawn_release;
pub mod start_header;
pub mod surface;
