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

//! The kept home's writer, the keep role: the wire from the run role and
//! the rule it feeds the data volume by.

mod client;
pub mod dirty;
mod disk;
pub mod keeper;
pub mod key;
pub mod open;
pub mod record;
mod ring;
pub mod rule;
mod run;
mod serve;
mod volume;
pub mod wire;

pub use run::{forget, keep_on, open, removed, renamed, sized, state, synced, wants, wrote};
pub use serve::serve;

pub use wire::home_of;
