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

//! The two buffers of a window and the swapchain over them. The compositor reads
//! the one shown; the bridge draws only in the other, taken once the
//! compositor released it (nonos_surface Swap, MkSurfaceFenceWait), so a
//! the frame of the guest is never composed half laid. Each buffer is registered,
//! shared read only with the compositor and, when it scans out client
//! buffers, with the display driver it names.

mod chain;
mod draw;
mod register;
mod types;

pub use types::{Buffers, Patience, BUFFERS};
