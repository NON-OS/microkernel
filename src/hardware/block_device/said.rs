// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Saying what each disk showed while the block layer chose, once per
//! change, and at most said_rule.rs LINES lines a boot.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::backend::Backend;
use super::said_rule::{next, spend, Spend};

/// The last line a driver's own report said, by its hash. Each disk keeps
/// its own in its row: a disk asked on every store read is said only when
/// what it shows changes.
static REPORT: AtomicU64 = AtomicU64::new(0);
/// Disk lines said this boot.
static SAID: AtomicU32 = AtomicU32::new(0);

pub(super) fn say(b: Backend, line: &str) {
    once((b.disk.said)(b.key), line);
    report(b);
}

/// What a driver that cannot write to the log reports of its search, once
/// per change: beside a disk line, and while the walk cannot ask its group
/// yet, as for a stick its driver has not found (boot_loop.rs).
pub(super) fn report(b: Backend) {
    if let Some(report) = b.disk.report.and_then(|r| r()) {
        once(&REPORT, &report);
    }
}

fn once(slot: &AtomicU64, text: &str) {
    let hash = text
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    if slot.swap(hash, Ordering::Relaxed) == hash {
        return;
    }
    let (Ok(said) | Err(said)) = SAID.fetch_update(Ordering::Relaxed, Ordering::Relaxed, next);
    match spend(said) {
        Spend::Line => crate::sys::serial::println(text.as_bytes()),
        Spend::Last => crate::sys::serial::println(b"[BLOCK] more disk lines this boot withheld"),
        Spend::Quiet => {}
    }
}
