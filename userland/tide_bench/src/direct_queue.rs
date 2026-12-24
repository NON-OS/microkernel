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
//! The reads Direct starts, as pieces on one list that `depth` threads
//! take in turn, each the next piece of the oldest span when it is done: the
//! drives always have `depth` reads in flight while any piece is left, with
//! no span waiting on its own slowest piece. Spans are handed back in the
//! order they were started, as the tide takes them; one that finishes early
//! waits in `early` for its turn.

use crate::direct_flight::Flight;
use crate::direct_span::{serve, Done, Job, Span};
use crate::parts::{layout, Part, PIECE};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use tide_engine::tide::{IoError, SpanBuf};

pub struct Queue {
    jobs: Sender<Job>,
    done: Receiver<Done>,
    outbox: Sender<Done>,
    parts: Arc<Vec<Part>>,
    /// The place of the next read started, and of the next one taken.
    started: u64,
    taken: u64,
    early: BTreeMap<u64, Result<SpanBuf, IoError>>,
    pub(crate) flight: Arc<Flight>,
}

impl Queue {
    /// `depth` threads (at least one) reading `parts`, adding to `read`.
    pub fn new(parts: Arc<Vec<Part>>, read: Arc<AtomicU64>, depth: usize) -> Queue {
        let (jobs, inbox) = channel::<Job>();
        let (outbox, done) = channel::<Done>();
        let (inbox, flight) = (Arc::new(Mutex::new(inbox)), Arc::new(Flight::default()));
        for _ in 0..depth.max(1) {
            let (inbox, outbox, parts, read, fl) =
                (inbox.clone(), outbox.clone(), parts.clone(), read.clone(), flight.clone());
            std::thread::spawn(move || loop {
                // The lock is held only to take a piece, never across a read.
                let job = inbox.lock().map_err(|_| ()).and_then(|r| r.recv().map_err(|_| ()));
                let Ok(job) = job else { break };
                fl.change(true);
                serve(&parts, job, &read, &outbox);
                fl.change(false);
            });
        }
        Queue { jobs, done, outbox, parts, started: 0, taken: 0, early: BTreeMap::new(), flight }
    }

    pub fn start(&mut self, start: u64, end: u64, mut buf: SpanBuf) {
        let place = self.started;
        self.started += 1;
        let pieces = match layout(&self.parts, (start, end), &mut buf, PIECE) {
            Ok(p) if !p.is_empty() => p,
            r => return drop(self.early.insert(place, r.map(|_| buf))),
        };
        // SAFETY: `start` is inside `bytes` (`layout` sized it), and moving
        // `buf` into the span below leaves its heap block where it is.
        let window = unsafe { buf.bytes.as_mut_ptr().add(buf.start) };
        let span = Arc::new(Span {
            place,
            bytes: end - start,
            buf: Mutex::new(Some(buf)),
            window,
            left: AtomicUsize::new(pieces.len()),
            failed: AtomicBool::new(false),
        });
        for p in pieces {
            // A send fails only once the threads stopped; the span then
            // never comes back and the matching take reports that.
            if self.jobs.send((span.clone(), p)).is_err() {
                let _ = self.outbox.send((place, Err(IoError::Device)));
                return;
            }
        }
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
