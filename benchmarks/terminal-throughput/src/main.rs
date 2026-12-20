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

//! `vt-throughput [reps]`: each workload timed and printed a line each.
//! `vt-throughput write <dir>`: each workload written to `<dir>/<name>.vt`,
//! the bytes another terminal is fed (cat in it) for the same row.

use std::path::Path;

use terminal_throughput::{line, throughput, workload, SIZE};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("write") {
        let Some(dir) = args.get(1) else {
            eprintln!("vt-throughput write <dir>");
            std::process::exit(2);
        };
        for (what, step) in workload::WORKLOADS {
            let path = Path::new(dir).join(format!("{}.vt", what.replace(' ', "-")));
            if let Err(e) = std::fs::write(&path, workload::generate(step, SIZE)) {
                eprintln!("{}: {e}", path.display());
                std::process::exit(1);
            }
        }
        return;
    }
    let reps = args.first().and_then(|r| r.parse().ok()).unwrap_or(5);
    for (what, step) in workload::WORKLOADS {
        let bytes = workload::generate(step, SIZE);
        println!("{}", line(what, bytes.len(), reps, throughput(&bytes, reps)));
    }
}
