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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! Every line of the code the coder wrote is on the screen, at the scale
//! each display gets.

use city_proofs::replay_to;

use super::work::{shot, PALINDROME};

/// The shipped run drawn with the first line of the code changed: when the
/// frame does not change, the first line is not on the screen.
fn first_line_shows(w: u32, h: u32) -> bool {
    let city = replay_to(PALINDROME, usize::MAX).expect("the run reads");
    let mut other = city.clone();
    for c in other.work.crew.values_mut() {
        c.said = c.said.replace("import re\n", "import os\n");
    }
    shot(&city, w, h) != shot(&other, w, h)
}

#[test]
fn every_line_of_the_code_shows_at_every_scale() {
    // The scale is global: this runs alone, as the recording footer does.
    const ALONE: &str = "CITY_WORK_LINES_ALONE";
    if std::env::var_os(ALONE).is_none() {
        let run = std::process::Command::new(std::env::current_exe().expect("test program"))
            .args(["work_lines::every_line_of_the_code_shows_at_every_scale", "--exact"])
            .env(ALONE, "1")
            .output()
            .expect("isolated work test");
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
        return;
    }
    // The scale a display gets (brand scale_rule): 1.25 at 1080p, 1.5 at
    // 1440p, 2 at 4K; and one to one on a small window.
    let sizes = [(1918, 976, 4), (1918, 976, 5), (2558, 1300, 6), (3836, 1952, 8)];
    for (w, h, quarters) in sizes {
        nonos_toolkit::design::scale::set_scale(quarters);
        assert!(first_line_shows(w, h), "{w}x{h} at {quarters} quarters hides line 1");
    }
}
