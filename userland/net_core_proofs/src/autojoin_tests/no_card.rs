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
//! A boot with no Wi-Fi card: autojoin's passes back off, doubling to a
//! minute, the plain line is said once, and a card that starts later is
//! tried at the next probe. Driven once a second as the serve loop's probe
//! turn drives it (`tick.rs`).

use crate::autojoin_machine::{Due, Machine, Step, NOT_YET_MS, NO_CARD_MAX_MS};

/// What `minutes` of probes came to with a card that starts at `card_at_ms`.
struct Run {
    passes: Vec<i64>,
    said: u32,
}

fn probes(minutes: i64, card_at_ms: Option<i64>) -> Run {
    let mut m = Machine::new();
    let card = |now: i64| card_at_ms.is_some_and(|at| now >= at);
    let mut run = Run { passes: Vec::new(), said: 0 };
    for now in (0..minutes * 60_000).step_by(1000) {
        match m.due(now) {
            Due::Nothing if m.waiting_for_card() && card(now) => m.card_seen(now),
            Due::Attempt => {
                run.passes.push(now);
                let step = if card(now) { Step::NoneInRange } else { Step::NoCard };
                m.after_attempt(now, step);
                if step == Step::NoCard && m.say_no_card() {
                    run.said += 1;
                }
            }
            _ => {}
        }
    }
    run
}

#[test]
fn with_no_card_the_passes_double_to_a_minute_and_say_so_once() {
    let run = probes(10, None);
    let gaps: Vec<i64> = run.passes.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(gaps[..5], [NOT_YET_MS, 6_000, 12_000, 24_000, 48_000]);
    assert!(gaps[5..].iter().all(|&g| g == NO_CARD_MAX_MS), "{gaps:?}");
    assert_eq!(run.passes.len(), 14, "ten minutes; at 3 s each it was 200");
    assert_eq!(run.said, 1);
}

#[test]
fn a_card_that_starts_late_is_tried_at_the_next_probe() {
    let run = probes(10, Some(200_000));
    // Seen at the probe of 200 s, which brings the pass to the next one; the
    // backoff alone would have waited until 213 s.
    let first = run.passes.iter().find(|&&t| t >= 200_000);
    assert_eq!(first, Some(&201_000), "{:?}", run.passes);
}

#[test]
fn a_pass_that_finds_the_card_ends_the_backoff() {
    let mut m = Machine::new();
    m.after_attempt(0, Step::NoCard);
    m.after_attempt(3_000, Step::NoCard);
    assert!(m.waiting_for_card());
    m.after_attempt(9_000, Step::NotYet);
    assert!(!m.waiting_for_card());
    assert_eq!(m.due(9_000 + NOT_YET_MS), Due::Attempt);
}
