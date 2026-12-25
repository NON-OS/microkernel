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

//! A copy of one large file made a slice at a time, so the window goes on
//! answering while it runs and can say how far it has got: "Copying 1.2 GB
//! of 4.0 GB". Cancel, or a write the disk refuses, removes the part made,
//! so no half copy is left; a copy the disk has no room for is refused
//! before a byte is written. Pure over a source and a sink (copy_vfs.rs
//! gives the vfs ones), so a host proof drives it.

use alloc::string::String;
use alloc::vec::Vec;

use super::full_words::{copy_said, UNREAD};
use super::human_size::human_size;

/// Where the bytes come from: `read` adds at most `want` to `out`, and
/// says how many; 0 at the end.
pub trait Source {
    fn read(&mut self, want: usize, out: &mut Vec<u8>) -> Result<usize, &'static str>;
}

/// Where they go: `append` writes at the end, `remove` closes the file and
/// takes it away.
pub trait Sink {
    fn append(&mut self, data: &[u8]) -> Result<(), &'static str>;
    fn remove(self);
}

/// Bytes asked of the source at a time, one vfs read.
pub const CHUNK: usize = 64 * 1024;
/// Bytes moved per tick, so a tick costs a few frames at most.
pub const PER_TICK: u64 = 2 * 1024 * 1024;
/// A file this large or larger is copied a slice at a time.
pub const LARGE: u64 = 8 * 1024 * 1024;

pub const NO_ROOM: &[u8] = b"Not enough room for this copy: delete files to make room";
pub const CANCELLED: &[u8] = b"Copy cancelled: nothing was kept";
pub const COPIED: &[u8] = b"copied";
pub const BUSY: &[u8] = b"A copy is running: Esc cancels it";

/// What a step came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Going,
    Done,
    /// The copy stopped with this vfs refusal of a write, and the part made
    /// is gone.
    Failed(&'static str),
    /// The source stopped answering a read, as a file on a drive pulled
    /// out does, with this vfs refusal; the part made is gone.
    Lost(&'static str),
}

pub struct CopyJob<S, K> {
    pub dest: String,
    pub total: u64,
    pub done: u64,
    src: S,
    sink: Option<K>,
    buf: Vec<u8>,
}

/// Whether a copy of `size` bytes fits in `free`; a disk that gives no
/// budget (None) is let try, and says so if it fills.
pub fn fits(size: u64, free: Option<u64>) -> bool {
    free.is_none_or(|free| size <= free)
}

/// Start a copy of `size` bytes to `dest`: one the disk has no room for is
/// refused with NO_ROOM before the source is opened or anything is made;
/// else the source is opened and the copy made empty where nothing is of
/// that name. The refusal comes back as the status words for it: UNREAD
/// for a source that would not open, and a refused copy as `copy_said`
/// words it.
pub fn begin<S: Source, K: Sink>(
    size: u64,
    free: Option<u64>,
    dest: String,
    open: impl FnOnce() -> Result<S, &'static str>,
    create: impl FnOnce() -> Result<K, &'static str>,
) -> Result<CopyJob<S, K>, &'static [u8]> {
    if !fits(size, free) {
        return Err(NO_ROOM);
    }
    let src = open().map_err(|_| UNREAD)?;
    let sink = create().map_err(copy_said)?;
    Ok(CopyJob::new(src, sink, size, dest))
}

impl<S: Source, K: Sink> CopyJob<S, K> {
    pub fn new(src: S, sink: K, total: u64, dest: String) -> Self {
        CopyJob { dest, total, done: 0, src, sink: Some(sink), buf: Vec::with_capacity(CHUNK) }
    }

    /// Move up to `budget` bytes. The end of the source is Done; a refused
    /// read or write removes the part made and is Failed.
    pub fn step(&mut self, budget: u64) -> Step {
        let mut moved = 0u64;
        while moved < budget {
            self.buf.clear();
            let read = match self.src.read(CHUNK, &mut self.buf) {
                Ok(n) => n,
                Err(e) => {
                    self.fail(e);
                    return Step::Lost(e);
                }
            };
            if read == 0 {
                self.sink = None;
                return Step::Done;
            }
            let Some(sink) = self.sink.as_mut() else { return Step::Done };
            if let Err(e) = sink.append(&self.buf[..read]) {
                return self.fail(e);
            }
            self.done += read as u64;
            moved += read as u64;
        }
        Step::Going
    }

    /// Stop here and take the part made away.
    pub fn cancel(mut self) {
        if let Some(sink) = self.sink.take() {
            sink.remove();
        }
    }

    fn fail(&mut self, e: &'static str) -> Step {
        if let Some(sink) = self.sink.take() {
            sink.remove();
        }
        Step::Failed(e)
    }

    /// "Copying 1.2 GB of 4.0 GB".
    pub fn words(&self) -> String {
        alloc::format!("Copying {} of {}", size_words(self.done), size_words(self.total))
    }
}

/// `bytes` as a person reads it: "512 bytes", "1.2 GB".
pub fn size_words(bytes: u64) -> String {
    if bytes < 1024 {
        return alloc::format!("{bytes} bytes");
    }
    let short = human_size(bytes);
    let (value, unit) = short.split_at(short.len() - 1);
    alloc::format!("{value} {unit}B")
}
