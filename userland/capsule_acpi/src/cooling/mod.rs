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

//! Cooling: fans and thermal zones found, temperatures read against their
//! trip points, and fans and passive limits driven to match, each tick.

mod apply;
mod ceilings;
mod drive;
mod find;
mod limits;
mod passive;
mod policy;
mod read;
mod report;
mod report_rule;
mod run_fan;
mod state;
mod tick;
mod trip_faults;

pub use find::find;
pub use state::Cooling;
pub use tick::{notified, tick};
