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

//! A TLS flight gathered a slice at a time. The same bounds `read_routed`
//! keeps, up to `first_ms` for anything, up to `quiet_ms` after each piece,
//! never more than `total_ms` in all, but held between slices instead of
//! waited out, so the window's thread reads what one slice brought, hands
//! it here, and goes back to painting. Pure: the clock is passed in, so
//! wallet_proofs drives it with a fake one.

use alloc::vec::Vec;

use super::super::bounds::Bounds;

#[path = "gather_take.rs"]
mod gather_take;

/// Where a gathered flight stands after a slice.
#[derive(Debug, PartialEq, Eq)]
pub enum Gathered {
    /// Not whole and still inside its bounds: read again on a later slice.
    More,
    /// What came, judged as it is.
    Whole(Vec<u8>),
    /// Nothing came in time, or more than a flight may hold.
    Nothing,
}

pub struct Gather {
    bounds: Bounds,
    start: i64,
    /// When the last piece came, or the start before any did.
    last: i64,
    out: Vec<u8>,
    /// The front of `out` that its reader found to hold nothing it waits
    /// for (not_yet): until more comes, the first wait runs on from the
    /// start and the quiet one has not begun.
    lead: usize,
}

impl Gather {
    pub fn new(bounds: Bounds, now: i64) -> Gather {
        Gather { bounds, start: now, last: now, out: Vec::new(), lead: 0 }
    }

    /// What came so far.
    pub fn so_far(&self) -> &[u8] {
        &self.out
    }

    /* A TLS 1.3 server may send its session tickets as soon as the
     * handshake ends, ahead of an answer a slow node is still working out.
     * Taken as the answer's first piece, they began the quiet wait, and an
     * answer later than it was judged on the tickets alone: cut short. */
    /// What came so far holds nothing of what is waited for: it is kept,
    /// and waited past under the first wait.
    pub fn not_yet(&mut self) {
        self.lead = self.out.len();
    }

    /// The stream broke: what came before the break is judged as it is.
    pub fn broke(&mut self) -> Gathered {
        self.finish()
    }

    fn finish(&mut self) -> Gathered {
        let out = core::mem::take(&mut self.out);
        if out.len() <= self.lead {
            Gathered::Nothing
        } else {
            Gathered::Whole(out)
        }
    }
}
