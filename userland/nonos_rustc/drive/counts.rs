// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The counts of a run, which the SUMMARY line prints. A run is never
//! resumed, so no step of it is counted a crash.

#[derive(Clone, Copy, Default)]
pub struct Counts {
    pub pass: u32,
    pub fail: u32,
}

impl Counts {
    pub fn total(&self) -> u32 {
        self.pass + self.fail
    }
}
