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
//! The direct reader opened, its answer said once on the log.

use super::{Direct, Fail};
use crate::stats::note;
use alloc::format;
use nonos_libc::mk_uptime_ms;

/// The longest a whole-file check goes without a line, in milliseconds.
const PERIOD_MS: u64 = 5000;

/// The direct reader for a model files as (bytes, sha256), or None, said:
/// the disk cannot be lent to, or nothing confines it, or a file on the
/// disk is not that of its catalogue.
pub fn open_said(files: &[(u64, [u8; 32])]) -> Option<Direct> {
    // The whole model is read and checked before its first token, minutes
    // for the largest: a line at least every PERIOD_MS, then the measure.
    let begun = mk_uptime_ms().max(0) as u64;
    let mut last = begun;
    let mut tick = |done: u64, total: u64| {
        let now = mk_uptime_ms().max(0) as u64;
        if now.saturating_sub(last) >= PERIOD_MS {
            last = now;
            let pct = (done * 100).checked_div(total).unwrap_or(100);
            note(
                format!(
                    "[TIDE] direct reads: checked {} of {} MiB, {pct}%\n",
                    done >> 20,
                    total >> 20
                )
                .as_bytes(),
            );
        }
    };
    match super::reader::open(files, &mut tick) {
        Ok(d) => {
            let (total, ms) = (
                files.iter().map(|f| f.0).sum::<u64>(),
                (mk_uptime_ms().max(0) as u64).saturating_sub(begun),
            );
            let mb_s = (total / 1000).checked_div(ms).unwrap_or(0);
            note(format!("[TIDE] direct reads: checked {} MiB in {ms} ms, {mb_s} MB/s; the drive writes the model's blocks into the read surface\n", total >> 20).as_bytes());
            Some(d)
        }
        // The disk plan has no import of the size of the file: the file is not
        // on this disk as an import, which the volume then says for itself.
        Err(Fail::Refused(e)) if e == i64::from(tide_abi::errno::ENOENT) => {
            note(b"[TIDE] direct reads: no import of the file's size on this disk; reading through the volume\n");
            None
        }
        Err(Fail::Refused(e)) => {
            note(
                format!("[TIDE] direct reads refused, errno {e}: reading through the volume\n")
                    .as_bytes(),
            );
            None
        }
        Err(Fail::Changed) => {
            note(b"[TIDE] direct reads: a file on the disk is not its catalogue's; reading through the volume\n");
            None
        }
    }
}
