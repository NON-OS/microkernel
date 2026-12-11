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

//! The audit record of a release root: one line for each enrolment asked
//! and each removal, naming the app, the release, the root prefix, the caps
//! and the answer, and never the code shown.

extern crate alloc;

use alloc::format;

use crate::security::{log_security_event, AuditSeverity};

/// The first eight bytes of `root` as one word, most significant first, as
/// the strip shows it.
pub fn root_prefix(root: &[u8; 32]) -> u64 {
    let mut word = [0u8; 8];
    word.copy_from_slice(&root[..8]);
    u64::from_be_bytes(word)
}

/// Record that the release `release` of `app` under `root`, holding `caps`,
/// ended as `answer`.
pub fn record(app: &[u8], release: u64, root: &[u8; 32], caps: u64, answer: &str, by: Option<u32>) {
    let app = core::str::from_utf8(app).unwrap_or("");
    let line = format!(
        "release root \"{}\" release {} root {:#018x} caps {:#x}: {}",
        app,
        release,
        root_prefix(root),
        caps,
        answer
    );
    let by = by.map(u64::from);
    log_security_event("dev_roots.release", AuditSeverity::Info, line, by, None, None);
}
