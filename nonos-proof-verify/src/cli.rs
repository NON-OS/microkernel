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

//! The command line: arguments to a report, its rendering and the exit code.
//! The binary and the browser build both call `cli`, so a page given the
//! same arguments and files answers exactly as the command does. Exit 0 only
//! for verified, 1 for failed, 2 for could-not-check (a usage error included).

use crate::report::{Report, Verdict};
use crate::run::{run_with, Reader};

mod help;
mod parse;

pub use help::HELP;
pub use parse::parse;

/// What a run prints and exits with.
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Run the command line `args` (without the program name), with files from
/// `read`.
pub fn cli(args: &[String], read: Reader) -> Output {
    // Options end at "--": past it, "--json" is the name of a file.
    let opts = &args[..args.iter().position(|a| a == "--").unwrap_or(args.len())];
    let json = opts.iter().any(|a| a == "--json");
    let out = |code, stdout: String| Output { code, stdout, stderr: String::new() };
    // Help and the version are commands, taken in the place of the command alone:
    // anywhere else they are an unknown option or the name of a file, never an
    // exit 0 for a run that verified nothing.
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => return out(0, HELP.into()),
        Some("-V" | "--version") => {
            return out(0, format!("nonos-proof-verify {}\n", env!("CARGO_PKG_VERSION")))
        }
        _ => {}
    }
    if args.first().is_some_and(|verb| verb == "device") {
        return crate::device::command(&args[1..], read, json);
    }
    if args.first().is_some_and(|verb| verb == "boot") {
        return crate::boot::command(&args[1..], read, json);
    }
    let (report, stderr) = match parse(args) {
        Ok(req) => (run_with(&req, read), String::new()),
        Err(e) => {
            let msg = format!("nonos-proof-verify: {e} (try --help)\n");
            (Report { refusal: Some((Verdict::CouldNotCheck, e)), ..Report::default() }, msg)
        }
    };
    let stdout = if json { report.json() } else { report.text() };
    Output { code: report.verdict().exit_code(), stdout, stderr }
}
