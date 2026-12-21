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

//! A read as the kernel makes it (serve.rs, fetch.rs), over a disk held in
//! memory with real BLAKE3 chunk hashes, for flow_tests.rs.

use std::cell::{Cell, RefCell};
use std::ops::Range;

use super::book::Look;
use super::checked::Checked;
use super::read_rule::{chunks, keep, piece, place, range, CHUNK, SECTOR, STEP};
use super::shelf::{Found, Shelf};

pub(super) const IO: i64 = -5;
pub(super) const INVAL: i64 = -22;
pub(super) const AGAIN: i64 = -11;
pub(super) const BADMSG: i64 = -74;
pub(super) const BODY: [u64; 2] = [2 * CHUNK + 100, 300];

pub(super) struct World {
    pub(super) disk: RefCell<Vec<u8>>,
    pub(super) reads: Cell<u32>,
    shelf: RefCell<Shelf<Vec<u8>>>,
    pub(super) starts: [u64; 2],
    sealed: [Vec<u8>; 2],
}

pub(super) fn world() -> World {
    let a = 4096;
    let b = a + 3 * CHUNK + 4096 * 2;
    let mut disk = vec![0u8; usize::try_from(b + 4096 * 2).expect("fits")];
    let mut sealed = [Vec::new(), Vec::new()];
    for (i, (&start, &len)) in [a, b].iter().zip(&BODY).enumerate() {
        let s = usize::try_from(start).expect("fits");
        let n = usize::try_from(len).expect("fits");
        for (k, byte) in disk[s..s + n].iter_mut().enumerate() {
            *byte = (k * 7 + i) as u8;
        }
        let at = s + n.div_ceil(4096) * 4096;
        let body = disk[s..s + n].to_vec();
        for (c, chunk) in body.chunks(CHUNK as usize).enumerate() {
            disk[at + 32 * c..at + 32 * c + 32].copy_from_slice(blake3::hash(chunk).as_bytes());
        }
        sealed[i] = disk[at..at + 32 * body.chunks(CHUNK as usize).count()].to_vec();
    }
    let shelf = RefCell::new(Shelf::new(2));
    World { disk: RefCell::new(disk), reads: Cell::new(0), shelf, starts: [a, b], sealed }
}

impl World {
    pub(super) fn fetch(&self, start: u64, run: &Range<u64>) -> Result<Vec<u8>, i64> {
        let at = place(0, self.disk.borrow().len() as u64 / SECTOR, start, run).ok_or(IO)?;
        let len = usize::try_from(run.end - run.start).map_err(|_| IO)?;
        let (mut own, mut done) = (Vec::new(), 0);
        while done < at.sectors {
            let n = (at.sectors - done).min(STEP);
            let from = usize::try_from((at.lba + done) * SECTOR).map_err(|_| IO)?;
            let step =
                self.disk.borrow().get(from..from + (n * SECTOR) as usize).ok_or(IO)?.to_vec();
            self.reads.set(self.reads.get() + 1);
            let got = (done * SECTOR) as usize..((done + n) * SECTOR) as usize;
            own.extend_from_slice(&step[keep(at.skip, len, &got).ok_or(IO)?]);
            done += n;
        }
        Ok(own)
    }

    pub(super) fn read(&self, i: usize, offset: u64, len: u64) -> Result<Vec<u8>, i64> {
        let want = range(BODY[i], offset, len).ok_or(INVAL)?;
        let start = self.starts[i];
        let look = self.shelf.borrow_mut().claim_hashes(i, 1, None);
        let hashes = match look {
            Look::Held(h) => h,
            Look::Refused => return Err(BADMSG),
            Look::Reading(_) => return Err(AGAIN),
            Look::Unread => {
                let at = BODY[i].div_ceil(4096) * 4096;
                let read = self.fetch(start, &(at..at + BODY[i].div_ceil(CHUNK) * 32))?;
                let ok = blake3::hash(&read) == blake3::hash(&self.sealed[i]);
                self.shelf.borrow_mut().settle_hashes(i, ok.then_some(read)).map_err(|_| BADMSG)?
            }
        };
        let mut out = vec![0u8; len as usize];
        for c in chunks(&want) {
            let p = piece(&want, c).ok_or(IO)?;
            match self.shelf.borrow().find(i, c) {
                Found::Hit(b) => {
                    out[p.at..p.at + p.to - p.from].copy_from_slice(&b[p.from..p.to]);
                    continue;
                }
                Found::Refused => return Err(BADMSG),
                Found::Miss => {}
            }
            let span = c * CHUNK..BODY[i].min(c * CHUNK + CHUNK);
            let read = self.fetch(start, &span)?;
            let checked = Checked::of(read, |b| {
                blake3::hash(b).as_bytes()[..] == hashes[32 * c as usize..][..32]
            });
            let mut shelf = self.shelf.borrow_mut();
            let b = shelf.settle(i, c, checked).map_err(|_| BADMSG)?;
            out[p.at..p.at + p.to - p.from].copy_from_slice(&b[p.from..p.to]);
        }
        Ok(out)
    }
}
