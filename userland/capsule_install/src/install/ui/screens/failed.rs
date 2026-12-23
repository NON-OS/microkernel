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

//! Why it stopped, in the words the writer gave, what state the disk is in,
//! and what to do. A write that stopped before the table was complete left
//! a disk that must not be booted; a read-back that failed left a complete
//! disk whose contents cannot be trusted. Both are said, in amber; a stop
//! before the first write is not, for the disk holds what it held. An
//! update that stopped left the data as it was, and is run again
//! (`failed_advice.rs`, `failed_text.rs`).

use alloc::format;
use alloc::string::String;

use nonos_blk_client::last_refusal;
use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::facts::capital;
use nonos_brand::screen::theme::{FG, HINT, REFUSED};

use crate::install::format::bytes;
use crate::install::state::{Outcome, State};

use super::failed_advice::{advice, Stop, Update};
use super::failed_request::{attempt_text, disk_text, request_text};
use super::failed_text::{REMOVAL_STOPPED, RETRY_OTHER, UNTOUCHED};
use super::reason::reason;
use super::section::section;

pub fn paint(state: &State, cv: &mut Canvas) {
    let outcome = state.outcome.as_ref();
    let why = outcome.and_then(|o| o.error.as_deref()).or(state.notice.as_deref());
    let why = why.unwrap_or("stopped for a reason the writer did not name");
    let y = section(cv, cv.l.body_y, "What happened", &reason(why), FG);
    let (now, retry) = left(state, outcome);
    /* Amber once a write was sent, and not before: `sent` is what the job
     * counted. Without an outcome nothing was started. */
    let colour = if outcome.is_some_and(|o| o.sent) { REFUSED } else { HINT };
    let mut y = section(cv, y, "The disk now", &now, colour);
    /* The one request the disk refused, as the driver answered it: on a
     * machine with no serial port this screen is the whole report. */
    let refused = last_refusal()
        .map(request_text)
        .or_else(|| outcome.and_then(|o| Some(attempt_text(o.request.as_deref()?, o.status))));
    if let Some(text) = refused.as_deref() {
        y = section(cv, y, "The request", &capital(text), HINT);
    }
    section(cv, y, "What to do", retry, FG);
}

/// What the disk holds now, by its name, and what to do.
fn left(state: &State, outcome: Option<&Outcome>) -> (String, &'static str) {
    let disk = disk_text(state).unwrap_or_else(|| "The disk".into());
    let Some(o) = outcome else {
        return (format!("{disk}. {UNTOUCHED}"), RETRY_OTHER);
    };
    if state.removing() {
        let left = if o.sent { REMOVAL_STOPPED } else { UNTOUCHED };
        return (format!("{disk}. {left}"), RETRY_OTHER);
    }
    /* A receipt exists only once the table and the flush went down. */
    let table_written = o.disk_guid[0] != b'-';
    let update = match (state.updating(), o.old_system) {
        (false, _) => Update::No,
        (true, true) => Update::AtTools,
        (true, false) => Update::AtSystem,
    };
    let advice = advice(Stop::of(o.stopped_by), o.sent, table_written, update);
    let (left, retry) = advice.said();
    let chosen = if advice.gone() { "The disk chosen was " } else { "" };
    let written = match o.sent {
        true => format!(" {} were written before it stopped.", bytes(o.bytes_written)),
        false => String::new(),
    };
    (format!("{chosen}{disk}. {left}{written}"), retry)
}
