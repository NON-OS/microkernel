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
//! The packetdrill-format runner (drill/) over its two sets: NONOS
//! scripts in drill/nonos, which every one must pass; and packetdrill
//! TCP suite, fetched at its pin by drill/run.sh and run only when asked
//! (DRILL_SUITE names its tcp/ tree, DRILL_REPORT where the report goes):
//! its verdicts are the report, not those of this test.

use std::path::Path;

use crate::drill::report::suite;

#[test]
fn every_nonos_script_passes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("drill/nonos");
    let (text, c) = suite(&dir);
    assert!(c.pass + c.core > 0, "the scripts ran:\n{text}");
    assert_eq!((c.fail, c.na), (0, 0), "\n{text}");
}

/// The scripts that hold only in the SYN profile the capsule ships, whose
/// SYNs carry its options: run in the normalised-syn lane.
#[cfg(feature = "normalised-syn")]
#[test]
fn every_shipped_nonos_script_passes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("drill/nonos_shipped");
    let (text, c) = suite(&dir);
    assert!(c.pass + c.core > 0, "the scripts ran:\n{text}");
    assert_eq!((c.fail, c.na), (0, 0), "\n{text}");
}

#[test]
#[ignore = "runs packetdrill's suite, fetched by drill/run.sh"]
fn packetdrill_suite() {
    let dir = std::env::var("DRILL_SUITE").expect("DRILL_SUITE: packetdrill's gtests/net/tcp");
    let (text, c) = suite(Path::new(&dir));
    if let Ok(out) = std::env::var("DRILL_REPORT") {
        std::fs::write(out, &text).expect("the report written");
    }
    println!("{text}");
    assert!(c.pass + c.core + c.fail + c.na > 0, "no script found under {dir}");
}
