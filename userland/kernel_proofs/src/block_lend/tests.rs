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
//! Every run of 0 to 4 pages, each page absent or one of three frames with
//! every mix of the user, write and exec bits, against no reached run and
//! against one that covers a frame: a lend gives back exactly the pages'
//! frames, in order, only when every page is that of the caller, writable, not
//! code, out of the reach of a device and named once, and a refusal is the
//! first rule the run breaks. The size ceiling and the device side are
//! held at their edges.

use super::rule::{admit, lend_frames, BufPage, LendRefusal, LEND_PAGES_MAX};

fn alphabet() -> Vec<Option<BufPage>> {
    let mut all = vec![None];
    for frame in [0x1000, 0x2000, 0x3000] {
        for bits in 0..8u8 {
            let (user, write, exec) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            all.push(Some(BufPage { frame, user, write, exec }));
        }
    }
    all
}

fn expected(pages: &[Option<BufPage>], reached: &[(u64, u64)]) -> Result<Vec<u64>, LendRefusal> {
    if pages.is_empty() {
        return Err(LendRefusal::Size);
    }
    let mut seen = Vec::new();
    for p in pages {
        let Some(p) = p else { return Err(LendRefusal::Unmapped) };
        let refusal = if !p.user {
            Some(LendRefusal::Unmapped)
        } else if !p.write {
            Some(LendRefusal::ReadOnly)
        } else if p.exec {
            Some(LendRefusal::Executable)
        } else if reached.iter().any(|&(s, l)| (s..s + l).contains(&p.frame)) {
            Some(LendRefusal::DeviceWindow)
        } else if seen.contains(&p.frame) {
            Some(LendRefusal::Twice)
        } else {
            None
        };
        if let Some(r) = refusal {
            return Err(r);
        }
        seen.push(p.frame);
    }
    Ok(seen)
}

fn runs(alpha: &[Option<BufPage>], len: usize, out: &mut Vec<Vec<Option<BufPage>>>) {
    if len == 0 {
        out.push(Vec::new());
        return;
    }
    let mut shorter = Vec::new();
    runs(alpha, len - 1, &mut shorter);
    for r in shorter {
        for &p in alpha {
            let mut longer = r.clone();
            longer.push(p);
            out.push(longer);
        }
    }
}

#[test]
fn every_short_run_is_lent_or_refused_by_its_first_broken_rule() {
    let alpha = alphabet();
    let reached_sets: [&[(u64, u64)]; 3] = [&[], &[(0x2000, 0x1000)], &[(0x0, 0x1001)]];
    let mut checked = 0u64;
    for len in 0..=4 {
        let mut all = Vec::new();
        runs(&alpha, len, &mut all);
        for pages in &all {
            for reached in reached_sets {
                assert_eq!(
                    lend_frames(pages, reached),
                    expected(pages, reached),
                    "{pages:?} {reached:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 1_000_000);
}

#[test]
fn a_lent_frame_is_always_a_writable_page_of_the_caller_no_device_reaches() {
    let alpha = alphabet();
    let reached = [(0x2000u64, 0x1000u64)];
    let mut all = Vec::new();
    runs(&alpha, 3, &mut all);
    for pages in &all {
        if let Ok(frames) = lend_frames(pages, &reached) {
            assert_eq!(frames.len(), pages.len());
            for (f, p) in frames.iter().zip(pages) {
                let p = p.expect("a lent page is mapped");
                assert!(p.user && p.write && !p.exec && p.frame == *f && *f != 0x2000);
            }
        }
    }
}

#[test]
fn the_ceiling_is_lent_and_one_page_past_it_is_refused() {
    let page = |i: usize| {
        Some(BufPage { frame: 0x1000 * (i as u64 + 1), user: true, write: true, exec: false })
    };
    let at: Vec<_> = (0..LEND_PAGES_MAX).map(page).collect();
    assert_eq!(lend_frames(&at, &[]).map(|f| f.len()), Ok(LEND_PAGES_MAX));
    let past: Vec<_> = (0..=LEND_PAGES_MAX).map(page).collect();
    assert_eq!(lend_frames(&past, &[]), Err(LendRefusal::Size));
}

#[test]
fn nothing_is_lent_to_an_unheld_or_unconfined_drive() {
    assert_eq!(admit(false, false), Err(LendRefusal::NoDevice));
    assert_eq!(admit(false, true), Err(LendRefusal::NoDevice));
    assert_eq!(admit(true, false), Err(LendRefusal::Unconfined));
    assert_eq!(admit(true, true), Ok(()));
}
