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

//! An agent feed body cut short, with bytes left over, a closed value
//! outside its set, a flag that is not 0 or 1, or a text that is not UTF-8
//! is refused; a kind that is not the feed is not read as one.

use agent_forge::nevl::{read_feed, Feed};

#[test]
fn a_bad_body_is_refused_and_other_kinds_are_not_the_feeds() {
    let review =
        Feed::Review { task: 1, agent: 2, attempt: 1, verdict: 0, reason: "ok".into() }.body();
    assert!(read_feed(0x010A, &review[..review.len() - 1]).is_some_and(|r| r.is_err()));
    let mut extra = review.clone();
    extra.push(0);
    assert!(read_feed(0x010A, &extra).is_some_and(|r| r.is_err_and(|e| e.contains("left over"))));
    let mut verdict = review.clone();
    verdict[8] = 3;
    assert!(read_feed(0x010A, &verdict).is_some_and(|r| r.is_err_and(|e| e.contains("outside"))));
    let mut case = Feed::TestCase {
        task: 1,
        attempt: 1,
        sealed: true,
        result: 1,
        duration_ms: 0,
        name: "t".into(),
    }
    .body();
    case[6] = 2;
    assert!(read_feed(0x0203, &case).is_some_and(|r| r.is_err()), "a flag of 2");
    let mut text = review;
    let n = text.len();
    text[n - 1] = 0xFF;
    assert!(read_feed(0x010A, &text).is_some_and(|r| r.is_err_and(|e| e.contains("UTF-8"))));
    assert_eq!(read_feed(0x0101, &[]), None, "task_open is NEVL v1's, not the feed's");
}
