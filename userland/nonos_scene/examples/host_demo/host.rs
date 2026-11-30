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

//! The host counters this harness reads, and nothing else.

use std::time::Instant;

use nonos_scene::drive::Totals;

pub fn read(since: Instant) -> Totals {
    let mut t = Totals { at_ms: since.elapsed().as_millis() as u64, ..Totals::default() };
    if let Ok(s) = std::fs::read_to_string("/proc/stat") {
        for l in s.lines() {
            let mut f = l.split_whitespace();
            match f.next() {
                Some("ctxt") => t.switches = f.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                Some("intr") => t.ipc = f.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                _ => {}
            }
        }
    }
    if let Ok(s) = std::fs::read_to_string("/proc/net/dev") {
        for l in s.lines().skip(2) {
            let Some((name, rest)) = l.split_once(':') else { continue };
            if name.trim() == "lo" {
                continue;
            }
            let f: Vec<u64> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            if f.len() >= 9 {
                t.net_in += f[0];
                t.net_out += f[8];
            }
        }
    }
    t
}

/// The terminal's size, from the controlling tty; 80x24 when there is none.
pub fn term_size() -> (usize, usize) {
    let tty = std::fs::File::open("/dev/tty").map(std::process::Stdio::from);
    let out = std::process::Command::new("stty")
        .arg("size")
        .stdin(tty.unwrap_or(std::process::Stdio::null()))
        .output();
    let parsed = out.ok().and_then(|o| {
        let s = String::from_utf8_lossy(&o.stdout).into_owned();
        let mut it = s.split_whitespace();
        Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?))
    });
    parsed.map_or((80, 24), |(r, c)| (c, r))
}

/// Set the controlling tty's mode, as `stty ARG` does.
pub fn stty(arg: &str) {
    let tty = std::fs::File::open("/dev/tty").map(std::process::Stdio::from);
    let _ = std::process::Command::new("stty")
        .arg(arg)
        .stdin(tty.unwrap_or(std::process::Stdio::null()))
        .status();
}
