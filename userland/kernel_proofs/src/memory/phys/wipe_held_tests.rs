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

//! The power-off wipe reaches what the quarantine holds (quarantine.rs
//! `scrub_held`): every run kept or lent, so each frame a swallowed free gave
//! back is scrubbed though no process, heap or grant names it any more; and
//! the DMA wipe counts it among what it could not reach, which the power-off
//! wipe says (power_end).

use super::quarantine;
use super::quarantine::Swallowed;

const QUARANTINE: &str = include_str!("../../../../../src/memory/phys/quarantine.rs");
const DMA_WIPE: &str = include_str!("../../../../../src/hardware/broker/dma/wipe.rs");

#[test]
fn every_run_held_is_handed_to_the_scrub_and_holds_every_swallowed_frame() {
    quarantine::clear();
    quarantine::hold(0x10_0000, 0x4000);
    quarantine::hold_lent(0x20_0000, 0x2000);
    quarantine::hold_lent(0x20_0000, 0x2000);
    let freed = [(0x10_1000, 2), (0x20_1000, 1)];
    for (start, frames) in freed {
        assert!(quarantine::swallow(Swallowed { start, frames, run: frames > 1, zero: true }));
    }
    let runs = quarantine::scrubbed(true, 0, 0).0;
    assert_eq!(runs, [(0x10_0000, 0x4000), (0x20_0000, 0x2000), (0x20_0000, 0x2000)]);
    for (start, frames) in freed {
        let end = start + frames * 4096;
        assert!(runs.iter().any(|&(s, l)| s <= start && end <= s + l), "{start:#x} not scrubbed");
    }
    quarantine::clear();
    assert_eq!(quarantine::scrubbed(true, 0, 0), (vec![], true), "no hold, nothing to scrub");
}

#[test]
fn the_walk_scrubs_every_run_or_says_it_did_not() {
    quarantine::clear();
    quarantine::hold(0x10_0000, 0x4000);
    quarantine::hold_lent(0x20_0000, 0x2000);
    let runs = vec![(0x10_0000, 0x4000), (0x20_0000, 0x2000)];
    assert_eq!(quarantine::scrubbed(true, 0, 0), (runs.clone(), true));
    assert_eq!(quarantine::scrubbed(true, 3, 3), (runs, true), "it gave up too soon");
    assert_eq!(quarantine::scrubbed(true, u32::MAX, 5), (vec![], false), "held, and not said");
    assert_eq!(quarantine::scrubbed(false, u32::MAX, 0), (vec![], true), "nothing was ever held");
    quarantine::clear();
}

#[test]
fn the_dma_wipe_scrubs_the_quarantine_and_counts_it() {
    let walk = "walk::scrub_runs(ANY.load(Ordering::Acquire), || HELD.try_lock(), scrub, again)";
    assert!(QUARANTINE.contains(walk));
    assert!(DMA_WIPE.contains("quarantine::scrub_held(scrub, again)"));
    assert!(DMA_WIPE.contains("(seen && kept && held).then_some(wiped)"));
}
