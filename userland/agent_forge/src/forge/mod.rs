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

//! A project run: the plan, the attempts of each task, the merges and the ship,
//! every step recorded as an NTGE event the replay has accepted.

mod again;
mod allowances;
mod apply;
mod attempt;
mod audit;
mod compose;
mod config;
mod error;
mod feed;
mod feed_run;
mod feed_steps;
mod guard;
mod hall;
mod heat;
mod limits;
mod links;
mod pay;
mod plan;
mod receipt;
mod recorder;
mod resume;
mod review;
mod run;
mod schedule;
mod setup;
mod shadow;
mod ship;
mod spec;
mod split;
mod steps;
mod talk;
mod tidy;
mod told;
mod trace;
mod verify;

pub use again::{again, red};
pub use audit::audit;
pub use compose::compose;
pub use config::Config;
pub use error::ForgeError;
pub use hall::{hall, run_shown, shown, HALL};
pub use heat::heat;
pub use plan::{folders, plan, single, Plan};
pub use recorder::Recorder;
pub use resume::resume_project;
pub use review::SEALED_JUDGE;
pub use run::{run_project, Order, Outcome};
pub use shadow::shadows;
pub use spec::write_spec;
