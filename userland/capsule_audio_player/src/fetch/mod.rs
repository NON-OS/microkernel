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

//! An MP3 downloaded from an address the person types into Search, over the
//! network the system routes everything through (Tor unless they chose
//! otherwise), and played.
//!
//! The download runs on one worker thread from its first call to its last
//! (libc's `WorkerSeat`, as Settings asks the Wi-Fi driver): net.anon holds a
//! stream for the thread that opened it, and vfs a file descriptor for the
//! thread that opened it, so every call of one download is made from one
//! thread. The window keeps painting; a tick reads the progress here and
//! picks the outcome up from the `Handoff`.
//!
//! The file is written to /tmp as it comes and moved into /home/nonos/music
//! only once it is whole and has been read as audio, so a refused download
//! never appears in the music folder.

extern crate alloc;

use alloc::string::String;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use nonos_download::DlUrl;
use nonos_libc::{Handoff, Look, WorkerSeat};
use spin::Mutex;

mod io;
mod job;
pub mod list;
pub mod name;
mod progress;
pub mod row_text;
mod said;

pub use progress::{line, progress, Stage};
pub(crate) use progress::{set_done, set_route, set_stage, set_total};
pub use said::transient;

/// How a download ended: the file's path in the music folder, or why there
/// is none and whether what came is kept to go on from.
pub type Outcome = Result<String, (&'static str, bool)>;

/// The address the worker is to fetch and the part file it writes, handed
/// over when it starts.
static ASKED: Mutex<Option<(DlUrl, String)>> = Mutex::new(None);
/// The person asked the running download to stop.
static CANCEL: AtomicBool = AtomicBool::new(false);
static ANSWER: Handoff<Outcome> = Handoff::new();
static SEAT: WorkerSeat = WorkerSeat::new();

/// Whether `text` is an address to download rather than words to search.
pub fn is_address(text: &str) -> bool {
    let t = text.trim();
    t.starts_with("https://") || t.starts_with("http://")
}

/// Start downloading `url` into `part`, going on from what `part` holds. The
/// refusal, said plainly, when it cannot start.
pub fn start(url: DlUrl, part: String) -> Result<(), &'static str> {
    if !ANSWER.claim() {
        return Err(said::ONE_AT_A_TIME);
    }
    CANCEL.store(false, Relaxed);
    *ASKED.lock() = Some((url, part));
    set_stage(Stage::Connecting);
    set_done(0);
    set_total(None);
    set_route("");
    match SEAT.spawn(work, 0) {
        Ok(_) => Ok(()),
        Err(_) => {
            ANSWER.release();
            set_stage(Stage::Idle);
            Err(said::NO_WORKER)
        }
    }
}

/// Ask the running download to stop. It stops at its next read, within a
/// couple of seconds, and keeps what came.
pub fn cancel() {
    CANCEL.store(true, Relaxed);
}

/// Whether the person asked the running download to stop.
pub(crate) fn cancelled() -> bool {
    CANCEL.load(Relaxed)
}

/// The outcome once the download has ended.
pub fn outcome() -> Option<Outcome> {
    match ANSWER.poll() {
        Look::Ready(answer) => {
            set_stage(Stage::Idle);
            Some(answer)
        }
        Look::Waiting | Look::Idle => None,
    }
}

fn work(_: usize) {
    let asked = ASKED.lock().take();
    let answer = match asked {
        Some((url, part)) => job::download(url, &part),
        None => Err((said::NO_WORKER, true)),
    };
    ANSWER.put(answer);
}
