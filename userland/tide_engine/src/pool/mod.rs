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
//! The engine has no threads of its own: whoever runs it hands it a pool.
//! Work is always split by output, each element computed whole by one
//! worker, so the number of workers never changes a result. `Crew` is the
//! pool NONOS capsule and the host bench both run, its threads sleeping
//! as the host says (`Park`).

mod chunks;
mod crew_post;
mod crew_sleep;
mod crew_state;
mod crew_tally;
mod crew_tune;
mod crew_work;
mod tune;

pub use chunks::{each, Pool, Serial};
pub(crate) use crew_state::settle;
pub use crew_state::{Crew, Park};
pub use crew_tally::Counts;
pub use tune::{Tune, HOLD, SEARCH};
