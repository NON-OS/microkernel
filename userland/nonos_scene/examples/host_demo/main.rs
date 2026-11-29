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

//! NONOS: it feeds `drive::Drive` the host's own counters, the Linux
//! analogues of what MkProcStat reports (context switches from
//! /proc/stat, interrupts standing in for IPC messages, and network bytes
//! from /proc/net/dev), and says so on its status line.
//!
//!   host_demo [--depth true|256|mono] [--ascii] [--seconds N] [--size CxR] [--keys]
//!   host_demo --bench

mod args;
mod bench;
mod bench_one;
mod host;
mod keys;
mod run;
mod status;

fn main() {
    let o = args::parse();
    if o.bench {
        bench::bench();
    } else {
        run::run(&o);
    }
}
