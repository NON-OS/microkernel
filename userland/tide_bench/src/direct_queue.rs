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
//! The reads Direct starts, served by `depth` threads at once, each span in
//! pieces `depth` at a time: a layer of the tide is one span, so pieces, not
//! spans, keep that many reads in flight. They are handed back in the order
//! they were started, as the tide takes them. Each read carries its place in
//! that order; one that finishes early waits in `early` for its turn.

use crate::parts::{fill_in, Part, PIECE};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use tide_engine::tide::{IoError, SpanBuf};

type Job = (u64, u64, u64, SpanBuf);
type Done = (u64, Result<SpanBuf, IoError>);

pub struct Queue {
    jobs: Sender<Job>,
    done: Receiver<Done>,
    /// The place of the next read started, and of the next one taken.
    started: u64,
    taken: u64,
    early: BTreeMap<u64, Result<SpanBuf, IoError>>,
}

impl Queue {
    /// `depth` threads (at least one) reading `parts`, adding to `read`.
    pub fn new(parts: Arc<Vec<Part>>, read: Arc<AtomicU64>, depth: usize) -> Queue {
        let (jobs, inbox) = channel::<Job>();
        let (outbox, done) = channel::<Done>();
        let inbox = Arc::new(Mutex::new(inbox));
        for _ in 0..depth.max(1) {
            let (inbox, outbox, parts, read) =
                (inbox.clone(), outbox.clone(), parts.clone(), read.clone());
            std::thread::spawn(move || loop {
                // The lock is held only to take a job, never across a read.
                let job = inbox.lock().map_err(|_| ()).and_then(|r| r.recv().map_err(|_| ()));
                let Ok((place, start, end, mut buf)) = job else { break };
                let r = fill_in(&parts, (start, end), &mut buf, (PIECE, depth)).map(|()| buf);
                read.fetch_add(end - start, Ordering::Relaxed);
                if outbox.send((place, r)).is_err() {
                    break;
                }
            });
        }
        Queue { jobs, done, started: 0, taken: 0, early: BTreeMap::new() }
    }

    pub fn start(&mut self, start: u64, end: u64, buf: SpanBuf) {
        // The threads live as long as `jobs`; a send fails only after they
        // stopped, and the matching take reports that.
        let _ = self.jobs.send((self.started, start, end, buf));
        self.started += 1;
    }

    /// The oldest read started, once it is read.
    pub fn take(&mut self) -> Result<SpanBuf, IoError> {
        let place = self.taken;
        let r = loop {
            if let Some(r) = self.early.remove(&place) {
                break r;
            }
            let (at, r) = self.done.recv().map_err(|_| IoError::Device)?;
            self.early.insert(at, r);
        };
        self.taken += 1;
        r
    }
}
