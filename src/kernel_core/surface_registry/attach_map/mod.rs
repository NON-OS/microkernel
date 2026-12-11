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

//! The surface attach map: which process has mapped which surface handle
//! at what base and length, with record, lookup, forget and snapshot
//! queries over one locked list.

mod forget;
mod forget_handle;
mod forget_pid;
mod lookup;
mod record;
pub mod snapshot;
mod state;

pub use forget::{forget, forget_at};
pub use forget_handle::forget_handle;
pub use forget_pid::forget_pid;
pub use lookup::lookup;
pub use record::record;
