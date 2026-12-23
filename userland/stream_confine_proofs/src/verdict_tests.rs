// NONOS Operating System (AGPL-3.0-or-later)
//! The verdict over every description of up to four streams on two units,
//! and every choice of which units are in service, which share their tables
//! and which streams each covers: unconfined only without `iommus`; attached
//! only when every unit named is in service and covers its stream, and
//! several units all share; refused otherwise.

use crate::hardware::broker::described::{DescribedIommus, MAX_DESCRIBED_STREAMS};
use crate::verdict::{verdict, Verdict};

/// A set of units 1 and 2.
fn names(set: u32) -> impl Fn(u32) -> bool {
    move |unit| set >> (unit - 1) & 1 == 1
}

#[test]
fn never_unconfined_behind_a_unit_and_attached_only_when_all_is_covered() {
    let ids = [(1u32, 0u32), (1, 1), (2, 0), (2, 1)];
    for count in 0..=MAX_DESCRIBED_STREAMS as u8 {
        for pick in 0..4u32.pow(count as u32) {
            let mut entries = [(0u32, 0u32); MAX_DESCRIBED_STREAMS];
            for (i, entry) in entries.iter_mut().take(count as usize).enumerate() {
                *entry = ids[(pick / 4u32.pow(i as u32) % 4) as usize];
            }
            let d = DescribedIommus::Streams { entries, count };
            let all = &entries[..count as usize];
            let both = [1, 2].iter().all(|u| all.iter().any(|e| e.0 == *u));
            for case in 0..256u32 {
                let (live, shares, mask) = (case & 3, case >> 2 & 3, case >> 4);
                let covered = |unit: u32, sid: u32| mask >> ((unit - 1) * 2 + sid) & 1 == 1;
                let got = verdict(&d, names(live), names(shares), covered);
                let held = all.iter().all(|&(u, s)| names(live)(u) && covered(u, s));
                let want_attach = count > 0 && held && (!both || shares == 3);
                assert_ne!(got, Verdict::Unconfined, "{d:?} left unconfined");
                assert_eq!(got == Verdict::Attach, want_attach, "{d:?} case {case:b}");
            }
        }
    }
}

#[test]
fn what_names_no_stream_asks_no_unit() {
    let never = |_: u32| panic!("asked about a unit nothing names");
    let stream = |_: u32, _: u32| panic!("asked about a stream nothing names");
    assert_eq!(verdict(&DescribedIommus::None, never, never, stream), Verdict::Unconfined);
    let bad = DescribedIommus::Unreadable(b"x");
    assert_eq!(verdict(&bad, never, never, stream), Verdict::Refuse(b"x"));
    // A count past the streams kept is refused, not cut to them.
    let entries = [(1, 0); MAX_DESCRIBED_STREAMS];
    let past = DescribedIommus::Streams { entries, count: MAX_DESCRIBED_STREAMS as u8 + 1 };
    let none = Verdict::Refuse(b"refused: iommus with no stream");
    assert_eq!(verdict(&past, never, never, stream), none);
}
