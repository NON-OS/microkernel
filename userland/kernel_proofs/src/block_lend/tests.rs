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
//! The refusals of a block lend, in the order the kernel asks them: the drive
//! side before the surface, every combination of both, and the page ceiling
//! at its edges, against the read surface engine.tide reads through. That
//! the drive writes a lent frame and never reads it is held through the
//! IOMMU model, in surface_import::lend_tests.

use super::rule::{
    admit, admit_surface, after_read, lent_pages, unmade, AfterRead, LendRefusal, Unmade,
    LEND_PAGES_MAX,
};
use super::tide_blocks::SURFACE;
use crate::import_read::rule::{plan, Ask, Extent, PAGE, SECTOR};

#[test]
fn nothing_is_lent_to_an_unheld_or_unconfined_drive() {
    assert_eq!(admit(false, false), Err(LendRefusal::NoDevice));
    assert_eq!(admit(false, true), Err(LendRefusal::NoDevice));
    assert_eq!(admit(true, false), Err(LendRefusal::Unconfined));
    assert_eq!(admit(true, true), Ok(()));
}

#[test]
fn a_surface_is_lent_only_attached_writable_and_within_the_ceiling() {
    let counts = [0, 1, 2, LEND_PAGES_MAX - 1, LEND_PAGES_MAX, LEND_PAGES_MAX + 1, usize::MAX];
    for attached in [false, true] {
        for writable in [false, true] {
            for held in counts {
                for wanted in counts {
                    let want = if !attached {
                        Err(LendRefusal::NotAttached)
                    } else if !writable {
                        Err(LendRefusal::NotWritable)
                    } else if wanted == 0 || wanted > LEND_PAGES_MAX {
                        Err(LendRefusal::Size)
                    } else if wanted > held {
                        Err(LendRefusal::Short)
                    } else {
                        Ok(())
                    };
                    let got = admit_surface(attached, writable, held, wanted);
                    assert_eq!(got, want, "{attached} {writable} {held} {wanted}");
                }
            }
        }
    }
}

#[test]
fn a_reader_holding_a_read_only_share_lends_nothing() {
    // The drive writes a lent surface, so a reader that may only read it,
    // a receiver of a read-only share, must not have it written for it.
    assert_eq!(admit_surface(true, false, 1, 1), Err(LendRefusal::NotWritable));
}

#[test]
fn only_the_pages_the_read_needs_are_lent() {
    // The read is planned before anything is lent, and the lend carries
    // the planned pages alone: a surface past the ceiling serves a one-page
    // read, lending that page and none of the rest.
    assert_eq!(admit_surface(true, true, 4 * LEND_PAGES_MAX, 1), Ok(()));
    assert_eq!(lent_pages(4 * LEND_PAGES_MAX, 1), 1);
    assert_eq!(lent_pages(LEND_PAGES_MAX, LEND_PAGES_MAX), LEND_PAGES_MAX);
}

#[test]
fn a_surface_shorter_than_the_read_is_refused_by_name() {
    assert_eq!(admit_surface(true, true, 2, 3), Err(LendRefusal::Short));
}

#[test]
fn a_full_read_surface_is_one_lend_at_the_ceiling() {
    // engine.tide reads through a surface of SURFACE bytes: a read that
    // fills it plans to exactly the pages of the ceiling and is lent, one sector
    // more is refused before anything is lent.
    let surface_pages = (SURFACE / PAGE) as usize;
    let extent = Extent { lba: 0, bytes: 2 * SURFACE };
    let ceiling = LEND_PAGES_MAX as u64;
    let ask = |len| Ask { offset: 0, len, buf: 0, buf_len: ceiling * PAGE };
    let full = plan(extent, ask(SURFACE), ceiling).unwrap();
    assert_eq!(full.pages as usize, LEND_PAGES_MAX);
    assert_eq!(admit_surface(true, true, surface_pages, full.pages as usize), Ok(()));
    assert!(plan(extent, ask(SURFACE + SECTOR), ceiling).is_err());
}

#[test]
fn a_map_the_unit_did_not_make_is_answered_by_what_it_left() {
    // Unconfined and a clean failure leave nothing reachable; a run the
    // unit half mapped and would not take back leaves the frames reachable,
    // so they are quarantined, and the reader is told only that it failed.
    assert_eq!(unmade(Unmade::Unconfined), (LendRefusal::Unconfined, false));
    assert_eq!(unmade(Unmade::Failed), (LendRefusal::Failed, false));
    assert_eq!(unmade(Unmade::Stranded), (LendRefusal::Failed, true));
}

#[test]
fn a_read_the_driver_did_not_answer_keeps_its_range_out_of_reuse() {
    // A read that timed out or came back garbled may still be in the
    // the queue of the drive: its range is held from the next lend until the driver
    // restarts, so a late write can only fault. One the driver answered is
    // finished and its range goes back.
    assert_eq!(after_read::<()>(&Ok(())), AfterRead::GiveBack);
    assert_eq!(after_read(&Err(())), AfterRead::Hold);
}

#[test]
fn a_domain_holding_too_much_is_lent_nothing_more() {
    // Runs held after unanswered reads come back only when the driver
    // restarts: past HELD_PAGES_MAX held pages, nothing more is lent to it,
    // by name, and the reader reads the copying way.
    use super::rule::{admit_held, HELD_PAGES_MAX};
    assert_eq!(HELD_PAGES_MAX, 4 * LEND_PAGES_MAX, "four whole lends");
    for held in [0, 1, HELD_PAGES_MAX - LEND_PAGES_MAX, HELD_PAGES_MAX - 1, HELD_PAGES_MAX] {
        for wanted in [1, 2, LEND_PAGES_MAX] {
            let want = if held + wanted > HELD_PAGES_MAX { Err(LendRefusal::Held) } else { Ok(()) };
            assert_eq!(admit_held(held, wanted), want, "{held} {wanted}");
        }
    }
    assert_eq!(admit_held(usize::MAX, 1), Err(LendRefusal::Held), "no wrap");
}
