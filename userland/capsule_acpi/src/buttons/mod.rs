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

//! The power and sleep buttons and the lid: found in the namespace, their
//! notifications read, and the lid's state told to the kernel.

mod find;
mod lid;
mod lid_rule;
mod notify;
mod state;

pub use find::find;
pub use lid::{read_lid, tick};
pub use notify::notified;
pub use state::Buttons;
