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

//! Where a download stands, which the worker writes as it goes and a tick
//! reads for the bar: the stage, the bytes so far, the length when the
//! server gave one, and the network it goes over.

extern crate alloc;

use alloc::string::String;
use core::sync::atomic::{AtomicU64, AtomicU8, Ordering::Relaxed};

use spin::Mutex;

use super::said;

/// Where the download stands, for the bar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Stage {
    Idle = 0,
    Connecting = 1,
    Securing = 2,
    Downloading = 3,
    Resuming = 4,
    Checking = 5,
}

static STAGE: AtomicU8 = AtomicU8::new(0);
static DONE: AtomicU64 = AtomicU64::new(0);
/// The file's length, 0 when the server did not say.
static TOTAL: AtomicU64 = AtomicU64::new(0);
/// The network the download goes over, in the words the bar uses.
static ROUTE: Mutex<&'static str> = Mutex::new("");

pub(crate) fn set_stage(s: Stage) {
    STAGE.store(s as u8, Relaxed);
}

pub(crate) fn set_done(n: u64) {
    DONE.store(n, Relaxed);
}

pub(crate) fn set_total(n: Option<u64>) {
    TOTAL.store(n.unwrap_or(0), Relaxed);
}

pub(crate) fn set_route(name: &'static str) {
    *ROUTE.lock() = name;
}

/// The bar's line while a download runs, empty when none is.
pub fn line() -> String {
    let (stage, done, total) = progress();
    said::progress_line(stage, done, total, *ROUTE.lock())
}

/// The stage, bytes so far, and the length when known.
pub fn progress() -> (Stage, u64, Option<u64>) {
    let stage = match STAGE.load(Relaxed) {
        1 => Stage::Connecting,
        2 => Stage::Securing,
        3 => Stage::Downloading,
        4 => Stage::Resuming,
        5 => Stage::Checking,
        _ => Stage::Idle,
    };
    let total = TOTAL.load(Relaxed);
    (stage, DONE.load(Relaxed), (total > 0).then_some(total))
}
