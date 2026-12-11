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

//! A request run to a report: files read, measurements taken, each trailer
//! checked. Every file that cannot be read, and every image that cannot be
//! measured, is a could-not-check, never a pass and never a failure. Files
//! come through a reader, the file system for the command line and the
//! page for the browser build, so both run this code and no other.

mod files;
mod image;
mod slots;

pub use files::{missing_file, read_file, read_file_within};
pub use image::against;
pub use slots::in_slot;

use image::{direct, measure};
use nonos_attest_path::root_words;
use slots::by_transcript;

use crate::report::{Outcome, Report, Verdict};

/// Files larger than this are refused unread: no image, trailer, root or
/// transcript the gates take comes near it.
pub const MAX_FILE: u64 = 1 << 30;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Capsule { image: String, caps: u64 },
    Kernel { image: String },
    Bootloader { image: String },
    Transcript { file: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub mode: Mode,
    pub root: Option<String>,
    pub trailers: Vec<String>,
    pub allow_dev: bool,
}

/// Where the named files of a request come from.
pub type Reader<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

fn read_root(read: Reader, path: &str) -> Result<[u8; 32], String> {
    let b = read(path)?;
    let root: [u8; 32] =
        b.try_into().map_err(|b: Vec<u8>| format!("root {path} is {} bytes, not 32", b.len()))?;
    root_words(&root).ok_or(format!("root {path} is not four canonical field words"))?;
    Ok(root)
}

/// Run `req` over the file system.
pub fn run(req: &Request) -> Report {
    run_with(req, &read_file)
}

/// Run `req` with its files from `read`.
pub fn run_with(req: &Request, read: Reader) -> Report {
    let mut report = Report::default();
    if req.trailers.is_empty() {
        report.refusal = Some((Verdict::CouldNotCheck, "no trailer given".into()));
        return report;
    }
    let given = match req.root.as_deref().map(|p| read_root(read, p)) {
        Some(Ok(r)) => Some(r),
        Some(Err(e)) => {
            report.refusal = Some((Verdict::CouldNotCheck, e));
            return report;
        }
        None => None,
    };
    match &req.mode {
        Mode::Transcript { file } => by_transcript(read, &mut report, file, given, req),
        mode => {
            let Some(root) = given else {
                report.refusal = Some((Verdict::CouldNotCheck, "no root given (--root)".into()));
                return report;
            };
            report.root = Some(root);
            let slot = measure(read, mode);
            for t in &req.trailers {
                report.subjects.push(direct(read, &root, mode, &slot, t, req.allow_dev));
            }
        }
    }
    report
}

fn outcome(r: Result<crate::check::Proof, crate::check::Refused>) -> Outcome {
    match r {
        Ok(p) => Outcome::Verified(p),
        Err(e) => Outcome::Failed(e.into()),
    }
}
