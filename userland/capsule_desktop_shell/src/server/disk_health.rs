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

//! Says, once, when this boot cannot save, from where the kernel boot disk
//! rule stands (state/disk_word.rs). A disk still on its way is said after
//! SHOWN_AFTER_MS as a notice; saving that is off for the boot is held as a
//! warning. No disk to keep is held too, but it is a state the kernel can
//! leave, so a disk kept or looked for later takes it down, and saving off
//! for the boot takes its place. One disk line is up at a time. The delay
//! only times what is shown: the kernel decides alone.

use core::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use nonos_app_skeleton::log_line::{say as log, Line};
use nonos_libc::install_source::{mk_install_source, INSTALL_SOURCE_DISK_STATE};

use super::backoff::Backoff;
use crate::render::sync_toast_layer;
use crate::state::disk_word::{disk_word, DiskWord, KEPT_LINE, NO_DISK_LINE, WAITING_LINE};
use crate::state::{Context, NotifyLevel};

static DONE: AtomicBool = AtomicBool::new(false);
static TOLD_WAITING: AtomicBool = AtomicBool::new(false);
/// NO_DISK_LINE is up.
static TOLD_NO_DISK: AtomicBool = AtomicBool::new(false);
/// When the disk was first seen on its way, or -1.
static WAITING_SINCE: AtomicI64 = AtomicI64::new(-1);
static GAP: Backoff = Backoff::new(500, 4000);
/// A stick a slow driver is still looking for takes seconds; only past
/// this is waiting worth a word.
const SHOWN_AFTER_MS: i64 = 20_000;

pub fn check(ctx: &mut Context) {
    if DONE.load(Ordering::Relaxed) || !GAP.due() {
        return;
    }
    GAP.missed();
    let mut record = [0u8; 4];
    let n = mk_install_source(INSTALL_SOURCE_DISK_STATE, 0, &mut record);
    let now = crate::server::toast_clock::now();
    match (n == 4).then(|| disk_word(&record)).flatten() {
        Some(DiskWord::Waiting) => {
            if TOLD_NO_DISK.swap(false, Ordering::Relaxed) {
                TOLD_WAITING.store(true, Ordering::Relaxed);
                ctx.toasts.replace(WAITING_LINE, NotifyLevel::Info, now, |t| t == NO_DISK_LINE);
                sync_toast_layer(ctx);
            }
            let since = match WAITING_SINCE.compare_exchange(
                -1,
                now.0,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => now.0,
                Err(at) => at,
            };
            if now.0.saturating_sub(since) >= SHOWN_AFTER_MS
                && !TOLD_WAITING.swap(true, Ordering::Relaxed)
            {
                ctx.toasts.push(WAITING_LINE, NotifyLevel::Info, now);
                sync_toast_layer(ctx);
            }
        }
        Some(DiskWord::Off(line)) => {
            DONE.store(true, Ordering::Relaxed);
            TOLD_NO_DISK.store(false, Ordering::Relaxed);
            ctx.toasts.replace_held(line, NotifyLevel::Warn, now, |t| {
                t == NO_DISK_LINE || t == WAITING_LINE
            });
            sync_toast_layer(ctx);
            let _ = log(&Line::new(b"SHELL").text(b"disk: ").text(line));
        }
        Some(DiskWord::NoDisk) => {
            if !TOLD_NO_DISK.swap(true, Ordering::Relaxed) {
                ctx.toasts
                    .replace_held(NO_DISK_LINE, NotifyLevel::Warn, now, |t| t == WAITING_LINE);
                sync_toast_layer(ctx);
                let _ = log(&Line::new(b"SHELL").text(b"disk: ").text(NO_DISK_LINE));
            }
        }
        Some(DiskWord::Settled) => {
            DONE.store(true, Ordering::Relaxed);
            if TOLD_NO_DISK.swap(false, Ordering::Relaxed) {
                ctx.toasts.replace(KEPT_LINE, NotifyLevel::Info, now, |t| t == NO_DISK_LINE);
                sync_toast_layer(ctx);
            }
        }
        // A record this desktop cannot read, or none: said in the log, once.
        None => {
            DONE.store(true, Ordering::Relaxed);
            let line = Line::new(b"SHELL").text(b"disk: no boot disk state read, status ");
            let _ = log(&line.num(n));
        }
    }
}
