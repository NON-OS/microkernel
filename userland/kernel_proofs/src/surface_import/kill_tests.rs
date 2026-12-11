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

//! The reader killed mid-read (src/hardware/broker/dma/import/fence.rs): its
//! exit drains the lend while the drive still has the read queued. The lend
//! is parked, not unmapped: the late write lands of the drive on a mapped page of
//! the lend and no write reaches an unmapped one; the frames never go back to
//! the allocator; the lend leaves the domain only on an answer to a request
//! sent after the park, which the driver serves after the read.

extern crate alloc;

use alloc::vec;

use super::kill_model::{lent, Kernel, DRIVER, FRAMES, IOVA, READER};
use super::model::Domain;
use super::out_rule::fenced;
use super::runs::PAGE;

#[test]
fn the_reader_killed_mid_read_leaves_no_write_on_an_unmapped_page_and_no_frame_freed() {
    let mut d = Domain { lend: true, ..Domain::default() };
    let mut k = Kernel { records: vec![lent(&mut d)], ..Kernel::default() };
    // A request the read of the reader was sent with, before the kill.
    let before = k.seq;
    k.exit(&mut d, READER);
    assert!(k.records.is_empty() && k.parked.len() == 1, "the lend is parked");
    for f in FRAMES {
        assert!(!k.freed(f), "frame {f:#x} freed with the read in the drive's queue");
    }
    // The drive finishes the read: every write lands on a page still mapped.
    for p in 0..FRAMES.len() as u64 {
        assert!(d.device_write(IOVA + p * PAGE), "late write at page {p} faulted");
    }
    // An answer to a request sent before the park fences nothing.
    k.answered(&mut d, DRIVER, before);
    assert_eq!(k.parked.len(), 1);
    // The answer of Another driver fences nothing.
    let after = k.seq;
    k.answered(&mut d, DRIVER + 1, after);
    assert_eq!(k.parked.len(), 1);
    // The answer of the driver to a request sent after the park: the read was
    // served first, and only now does the lend leave the domain.
    k.answered(&mut d, DRIVER, after);
    assert!(k.parked.is_empty());
    assert!(d.pages.is_empty() && d.cached.is_empty(), "the lend still mapped");
    for f in FRAMES {
        assert!(!k.freed(f), "a kept frame came back");
    }
}

#[test]
fn a_scanout_import_drained_at_exit_goes_at_once() {
    let mut d = Domain::default();
    let mut i = lent(&mut d);
    (i.pid, i.lender, i.device_writes) = (READER, READER, false);
    let mut k = Kernel { records: vec![i], ..Kernel::default() };
    k.exit(&mut d, READER);
    assert!(k.parked.is_empty() && d.pages.is_empty());
    assert!(FRAMES.iter().all(|&f| k.freed(f)));
}

#[test]
fn the_fence_is_strict() {
    for parked in 0..8u64 {
        for sent in 0..8u64 {
            assert_eq!(fenced(parked, sent), parked < sent);
        }
    }
}
