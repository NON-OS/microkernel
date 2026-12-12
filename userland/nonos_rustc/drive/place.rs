// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where a run is: the next step and the counts so far, kept in the file
//! `at` of the work directory and written before each step, so a resume
//! after a step that ended the process knows which step that was.

use std::fs;

#[derive(Clone, Copy, Default)]
pub struct Counts {
    pub pass: u32,
    pub fail: u32,
    pub crash: u32,
}

impl Counts {
    pub fn total(&self) -> u32 {
        self.pass + self.fail + self.crash
    }
}

/// Write the place: `next` and the counts. Returns why it was not written.
pub fn write(next: usize, c: &Counts) -> Result<(), String> {
    let line = format!("{next} {} {} {}\n", c.pass, c.fail, c.crash);
    fs::write("at", line).map_err(|e| format!("PLACE {next} not written: {e}"))
}

/// The place a resume starts from: the step that was running and the
/// counts before it; None when no run left a place.
pub fn read(steps: usize) -> Option<(usize, Counts)> {
    let text = fs::read_to_string("at").ok()?;
    let n: Vec<u32> = text.split_whitespace().map(str::parse).collect::<Result<_, _>>().ok()?;
    match n[..] {
        [at, pass, fail, crash] if (at as usize) <= steps => {
            Some((at as usize, Counts { pass, fail, crash }))
        }
        _ => None,
    }
}
