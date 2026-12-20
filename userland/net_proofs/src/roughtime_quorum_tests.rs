// NONOS Operating System (AGPL-3.0-or-later)

//! The clock is set from Roughtime only when three or more servers share an
//! offset no wider than the stated bound: fewer servers, servers that do not
//! overlap, or an overlap too wide, set nothing and say which.

use crate::roughtime::quorum::{agree, sample, NoQuorum, Sample, MAX_SPREAD_MS, QUORUM};
use crate::roughtime::verify::Answer;

fn s(lo_ms: i64, hi_ms: i64) -> Sample {
    Sample { lo_ms, hi_ms }
}

#[test]
fn an_answer_bounds_the_offset_by_its_radius_and_the_round_trip() {
    let a = Answer { midp: 1_000, radi: 3 };
    assert_eq!(
        sample(a, 500_000, 502_000),
        Some(s(1_000_000 - 3_000 - 502_000, 1_000_000 + 3_000 - 500_000))
    );
    assert_eq!(sample(a, 502_000, 500_000), None, "received before it was sent");
    assert_eq!(sample(Answer { midp: u64::MAX, radi: 3 }, 0, 0), None, "a time out of range");
}

#[test]
fn three_servers_that_overlap_set_the_middle_of_their_overlap() {
    assert_eq!(QUORUM, 3);
    assert_eq!(agree(&[s(0, 6_000), s(2_000, 8_000), s(1_000, 4_000)]), Ok(3_000));
    assert_eq!(agree(&[s(0, 1_000), s(1_000, 2_000), s(1_000, 3_000)]), Ok(1_000), "touching");
}

#[test]
fn one_server_that_lies_is_outvoted_by_three() {
    let liar = s(3_600_000, 3_606_000);
    assert_eq!(agree(&[s(0, 6_000), liar, s(2_000, 8_000), s(1_000, 4_000)]), Ok(3_000));
}

#[test]
fn too_few_or_disagreeing_servers_set_nothing() {
    assert_eq!(agree(&[s(0, 6_000), s(1_000, 4_000)]), Err(NoQuorum::TooFew));
    let apart = [s(0, 1_000), s(2_000, 3_000), s(4_000, 5_000)];
    assert_eq!(agree(&apart), Err(NoQuorum::Disagree));
    assert_eq!(
        agree(&[s(0, 6_000), s(1_000, 4_000), s(3_600_000, 3_606_000)]),
        Err(NoQuorum::Disagree)
    );
}

#[test]
fn an_overlap_wider_than_the_bound_sets_nothing() {
    let wide = MAX_SPREAD_MS + 1;
    assert_eq!(agree(&[s(0, wide), s(0, wide), s(0, wide)]), Err(NoQuorum::TooWide));
    assert_eq!(
        agree(&[s(0, MAX_SPREAD_MS), s(0, MAX_SPREAD_MS), s(0, MAX_SPREAD_MS)]),
        Ok(MAX_SPREAD_MS / 2)
    );
}
