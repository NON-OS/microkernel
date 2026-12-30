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

//! A boot that stops at a notice on the panel names the power button: past
//! the notice nothing reads a key or restarts the machine. Every stop goes
//! through the one notice that adds that line (sys/boot_log/notice_screen.rs
//! `stop_at_notice`); a notice drawn and then halted by hand would leave the
//! person a screen that says to restart a machine that cannot. The power-off
//! that firmware did not carry out says it is safe to switch off, its own
//! words (arch/power/stranded.rs). The kernel reads every file under src/ as
//! it stands.

use std::fs;
use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("src/ reads") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn every_stop_at_a_notice_names_the_power_button() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let mut stops = 0;
    for f in files {
        let text = fs::read_to_string(&f).expect("a source reads");
        let name = f.to_string_lossy().replace('\\', "/");
        if name.ends_with("sys/boot_log/notice_screen.rs")
            || name.ends_with("arch/power/stranded.rs")
        {
            continue;
        }
        stops += text.matches("stop_at_notice(").count();
        let by_hand = text.contains("show_notice(") && text.contains("halt_loop()");
        assert!(!by_hand, "{name} draws a notice and halts without naming the power button");
    }
    assert!(stops >= 4, "{stops} stops go through the notice that names the power button");
    let screen = fs::read_to_string(root.join("sys/boot_log/notice_screen.rs")).unwrap();
    assert!(
        screen.contains("hold the power button"),
        "the stop line does not name the power button"
    );
}
