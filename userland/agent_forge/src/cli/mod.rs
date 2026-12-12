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

//! The `forge` command: what each word does, as functions the binary calls.

mod apply;
mod approver;
mod args;
mod base;
mod bench;
mod bench_check;
mod bench_one;
mod check;
mod config;
mod describe;
mod digest;
mod examples;
mod found;
mod machine;
mod memory;
mod models;
mod new;
mod overnight;
mod overnight_run;
mod pack;
mod passes;
mod pins;
mod project;
mod replay;
mod run;
mod shipped;
mod spec;
mod testers;
mod watch;

pub use apply::apply;
pub use approver::approver;
pub use args::Args;
pub use base::read_base;
pub use bench::bench;
pub use bench_check::bench_check;
pub use check::check;
pub use config::config;
pub use examples::examples;
pub use found::{find, pinned, shipped_list};
pub use machine::{bytes, keyring, machine};
pub use memory::{available_mib, free_mib};
pub use models::{models_dir, models_list, shipped};
pub use new::{new, rebuild, slug};
pub use overnight::report;
pub use pack::pack;
pub use passes::{asked, passes};
pub use pins::{check_pins, ids, keep_pins, lock, pins};
pub use project::{read_project, seal_root_of};
pub use replay::replay;
pub use run::{engine, run};
pub use shipped::{agents_for, agents_named, Agents, AGENTS};
pub use spec::{hall, spec};
pub use testers::testers;
