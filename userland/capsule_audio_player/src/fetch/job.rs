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

//! One download, start to end, on the worker thread: connect over the chosen
//! route, TLS with the chain checked for the host, the request, the answer
//! judged (`nonos_download::decide`), the body written to /tmp as it comes,
//! resumed from where it stopped when the connection drops, checked as audio,
//! and moved into the music folder.

use nonos_app_skeleton::clients::vfs;
use nonos_download::{Chunked, DlUrl};
use nonos_libc::mk_getpid;

use super::said::transient;

mod attempt;
mod body;
mod head;

/// Connections a download may take: the first, then resumes after drops.
const TRIES: u32 = 6;
/// No byte for this long and the connection is given up for a resume.
const IDLE_MS: i64 = 60_000;
/// The longest response head read.
const HEAD_MAX: usize = 32 * 1024;
/// Bytes kept from the start of the file for the audio check.
const LEAD: usize = 64 * 1024;

/// How one connection ended.
enum Step {
    Redirect(DlUrl),
    Whole,
    Dropped,
    Refuse(&'static str),
}

/// The connection ended: whole when the length was met, or when there was
/// no length and the body ran to the close; dropped otherwise.
fn ended(written: u64, total: Option<u64>, chunks: Option<&Chunked>) -> Step {
    match (total, chunks) {
        (_, Some(c)) if c.done() => Step::Whole,
        (_, Some(_)) => Step::Dropped,
        (Some(t), None) if written >= t => Step::Whole,
        (Some(_), None) => Step::Dropped,
        (None, None) if written > 0 => Step::Whole,
        (None, None) => Step::Dropped,
    }
}

/// Download `url` into `part`, going on from what `part` already holds, and
/// move it into the music folder once it is whole and audio. On a stop that
/// may be gone on from (`said::transient`) the part is kept; otherwise it is
/// deleted.
pub fn download(url: DlUrl, part: &str) -> super::Outcome {
    let pid = mk_getpid();
    attempt::attempt(pid, url, part).map_err(|why| {
        let keep = transient(why);
        if !keep {
            let _ = vfs::unlink(pid, part.as_bytes());
        }
        (why, keep)
    })
}
