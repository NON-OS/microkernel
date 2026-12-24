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

use crate::direct_queue::Queue;
use crate::parts::{fill, Part};
use std::fs::File;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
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

pub struct Direct {
    parts: Arc<Vec<Part>>,
    queue: Queue,
    free: Vec<SpanBuf>,
    read: Arc<AtomicU64>,
    scratch: SpanBuf,
    waited: Duration,
}

impl Direct {
    /// The parts, read with up to `depth` reads in flight at once.
    pub fn new(parts: Vec<Part>, depth: usize) -> Direct {
        let parts = Arc::new(parts);
        let read = Arc::new(AtomicU64::new(0));
        let queue = Queue::new(parts.clone(), read.clone(), depth);
        Direct {
            parts,
            queue,
            free: Vec::new(),
            read,
            scratch: SpanBuf::new(),
            waited: Duration::ZERO,
        }
    }

    /// Seconds the tide spent waiting for spans it took, so a run tells
    /// the drive holding it back from the compute holding it back.
    pub fn waited(&self) -> f64 {
        self.waited.as_secs_f64()
    }

    /// Seconds the drives had no read of this reader in flight, and the
    /// mean number in flight, since the first read.
    pub fn flight(&self) -> (f64, f64) {
        self.queue.flight.said()
    }
}

impl Prefetch for Direct {
    fn start(&mut self, start: u64, end: u64) {
        let buf = self.free.pop().unwrap_or_default();
        self.queue.start(start, end, buf);
    }

    fn take(&mut self) -> Result<SpanBuf, IoError> {
        let t = Instant::now();
        let got = self.queue.take();
        self.waited += t.elapsed();
        got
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
