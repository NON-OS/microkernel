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
mod args;
mod base;
mod bench;
mod bench_check;
mod bench_one;
mod check;
mod config;
mod describe;
mod examples;
mod machine;
mod pack;
mod pins;
mod project;
mod replay;
mod run;
mod spec;
mod testers;

pub use apply::apply;
pub use args::Args;
pub use base::read_base;
pub use bench::bench;
pub use bench_check::bench_check;
pub use check::check;
pub use config::config;
pub use examples::examples;
pub use machine::{bytes, keyring, machine};
pub use pack::pack;
pub use pins::{check_pins, ids, keep_pins, lock, pins};
pub use project::{read_project, seal_root_of};
pub use replay::replay;
pub use run::{engine, run};
pub use spec::{hall, spec};
pub use testers::testers;
