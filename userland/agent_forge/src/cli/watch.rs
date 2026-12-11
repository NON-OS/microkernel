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

//! What a person reads while a build runs: each step as the run records
//! it, on the error stream with the time since the command began, so what
//! the command answers stays alone on its output. `--quiet on` says nothing.

use std::sync::OnceLock;
use std::time::Instant;

use super::args::Args;
use crate::forge::Config;

static BEGAN: OnceLock<Instant> = OnceLock::new();

/// `cfg`, with this terminal as the watcher of its builds unless the flags
/// ask for quiet.
pub fn watched(a: &Args, mut cfg: Config) -> Config {
    BEGAN.get_or_init(Instant::now);
    if a.get("quiet") != Some("on") {
        cfg.say = Some(said);
    }
    cfg
}

fn said(line: &str) {
    let s = BEGAN.get_or_init(Instant::now).elapsed().as_secs();
    eprintln!("[{:02}:{:02}] {line}", s / 60, s % 60);
}

/// Says `line` to the person watching, unless the flags ask for quiet:
/// for what a command does before its run has a recorder to tell it.
pub fn tell(a: &Args, line: &str) {
    if a.get("quiet") != Some("on") {
        said(line);
    }
}
