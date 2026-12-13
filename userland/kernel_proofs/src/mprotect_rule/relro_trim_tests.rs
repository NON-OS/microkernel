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

//! What is left of the RELRO span once MkMunmap takes part of it, by the
//! rule of the kernel (memory/paging/manager/api/relro_trim.rs), against
//! every cut over a small span.

use super::relro_trim::trimmed;

const SPAN: (u64, u64) = (4, 8);

#[test]
fn a_cut_apart_from_the_span_leaves_it() {
    assert_eq!(trimmed(SPAN, 0, 4), Some(SPAN));
    assert_eq!(trimmed(SPAN, 8, 12), Some(SPAN));
}

#[test]
fn a_cut_over_an_end_trims_it_and_over_all_takes_it() {
    assert_eq!(trimmed(SPAN, 2, 6), Some((6, 8)));
    assert_eq!(trimmed(SPAN, 6, 10), Some((4, 6)));
    assert_eq!(trimmed(SPAN, 4, 8), None);
    assert_eq!(trimmed(SPAN, 0, 12), None);
}

#[test]
fn a_cut_inside_keeps_it_whole() {
    assert_eq!(trimmed(SPAN, 5, 7), Some(SPAN));
}

/// Over every cut: no page left mapped in the span loses its refusal, and
/// no page of the cut keeps it unless the cut lies inside the span.
#[test]
fn every_cut_refuses_no_less_than_what_is_left() {
    for (start, end) in (0..12u64).flat_map(|s| (s + 1..=12).map(move |e| (s, e))) {
        let left = trimmed(SPAN, start, end);
        let inside = |p: u64| left.is_some_and(|(lo, hi)| p >= lo && p < hi);
        for p in SPAN.0..SPAN.1 {
            let cut = p >= start && p < end;
            if !cut {
                assert!(inside(p), "page {p} of cut {start}..{end}");
            } else if start <= SPAN.0 || end >= SPAN.1 {
                assert!(!inside(p), "page {p} of cut {start}..{end}");
            }
        }
    }
}
