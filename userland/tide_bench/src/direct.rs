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
//! The reader of the tide on a host: a thread that reads spans of the model file
//! with O_DIRECT, so the bytes of every wave come from the drive and none from
//! the page cache, into buffers whose data starts on a 4 KiB boundary as
//! direct I/O requires. NONOS reads by NVMe DMA instead (the same trait).

use crate::parts::{fill, Part};
use std::fs::File;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use tide_engine::tide::{IoError, Prefetch, SpanBuf};

/// Direct I/O alignment for offsets, lengths and memory.
pub const ALIGN: u64 = 4096;

#[cfg(target_arch = "aarch64")]
const O_DIRECT: i32 = 0o200000;
#[cfg(not(target_arch = "aarch64"))]
const O_DIRECT: i32 = 0o40000;

pub fn open(path: &std::path::Path, direct: bool) -> std::io::Result<File> {
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(if direct { O_DIRECT } else { 0 })
        .open(path)
}

/// Fills `buf` with the bytes of the file from `start` (rounded down to ALIGN)
/// through `end`: the data begins at an aligned address inside the vector,
/// and a read that meets the end of the file leaves zeros after it.
type Job = (u64, u64, SpanBuf);

pub struct Direct {
    parts: Arc<Vec<Part>>,
    jobs: Sender<Job>,
    done: Receiver<Result<SpanBuf, IoError>>,
    free: Vec<SpanBuf>,
    read: Arc<AtomicU64>,
    scratch: SpanBuf,
}

impl Direct {
    pub fn new(parts: Vec<Part>) -> Direct {
        let parts = Arc::new(parts);
        let read = Arc::new(AtomicU64::new(0));
        let (jobs, inbox) = channel::<Job>();
        let (outbox, done) = channel();
        let (f, n) = (parts.clone(), read.clone());
        std::thread::spawn(move || {
            for (start, end, mut buf) in inbox {
                let r = fill(&f, start, end, &mut buf).map(|()| buf);
                n.fetch_add(end - start, Ordering::Relaxed);
                if outbox.send(r).is_err() {
                    break;
                }
            }
        });
        Direct { parts, jobs, done, free: Vec::new(), read, scratch: SpanBuf::new() }
    }
}

impl Prefetch for Direct {
    fn start(&mut self, start: u64, end: u64) {
        let buf = self.free.pop().unwrap_or_default();
        // The reader thread lives as long as `jobs`; a send fails only after
        // it stopped, and the matching take reports that.
        let _ = self.jobs.send((start, end, buf));
    }

    fn take(&mut self) -> Result<SpanBuf, IoError> {
        self.done.recv().map_err(|_| IoError::Device)?
    }

    fn give(&mut self, buf: SpanBuf) {
        self.free.push(buf);
    }

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<(), IoError> {
        let end = offset + out.len() as u64;
        fill(&self.parts, offset, end, &mut self.scratch)?;
        self.read.fetch_add(out.len() as u64, Ordering::Relaxed);
        let at = (offset - self.scratch.base) as usize;
        out.copy_from_slice(&self.scratch.data()[at..at + out.len()]);
        Ok(())
    }

    fn bytes_read(&self) -> u64 {
        self.read.load(Ordering::Relaxed)
    }
}
