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

mod admit;
mod dispatch;
mod fs_gate;
mod gates;
pub mod generation;
mod grow;
mod handlers;
mod link_follow;
mod link_rules;
mod link_walk;
mod reap;
mod runner;
mod seeder;
mod seeder_busy;
mod seeder_idle;
mod seeder_step;
mod slow_op;

pub use runner::run;

// The boot load asks it of every record (store/fdtable/packages.rs).
pub(crate) use handlers::path::never_staged;
