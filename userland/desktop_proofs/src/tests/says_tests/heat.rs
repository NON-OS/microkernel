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

//! The machine's heat in words (state/indicators/heat_text.rs), from the
//! word MkBatteryStatus's state form gives: "Running hot" once bit 15 says a
//! zone is at or past a mark, with the degrees bits 32-39 hold; nothing
//! otherwise; never a number the word does not hold; a narrow bar gives up
//! words before the warning; and never a word that says the processor is
//! slowed.

use crate::heat_text::{fitted, label, Heat, HOTTEST_C, LABEL_MAX};

const HOT: i64 = 1 << 15;
const PRESENT: i64 = 1 << 8;

fn degrees(c: i64) -> i64 {
    c << 32
}

fn said(h: Heat) -> String {
    let mut buf = [0u8; LABEL_MAX];
    let n = label(h, &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

#[test]
fn without_the_bit_the_bar_says_nothing() {
    assert_eq!(Heat::from_state(57 | PRESENT), Heat::Cool);
    assert_eq!(
        Heat::from_state(57 | PRESENT | degrees(92)),
        Heat::Cool,
        "degrees alone are no mark"
    );
    assert_eq!(Heat::from_state(-19), Heat::Cool, "no battery word");
    assert_eq!(Heat::from_state(-95), Heat::Cool, "no report");
    assert_eq!(said(Heat::Cool), "");
}

#[test]
fn the_bit_says_running_hot_with_the_degrees() {
    for rest in [0, 57 | PRESENT, 0xFF | PRESENT | (1 << 14)] {
        assert_eq!(Heat::from_state(rest | HOT | degrees(92)), Heat::Hot(Some(92)), "{rest:#x}");
        assert_eq!(Heat::from_state(rest | HOT), Heat::Hot(None));
    }
    assert_eq!(said(Heat::Hot(Some(92))), "Running hot, 92 °C");
    assert_eq!(said(Heat::Hot(None)), "Running hot");
    assert_eq!(said(Heat::Hot(Some(5))), "Running hot, 5 °C");
    assert_eq!(said(Heat::Hot(Some(HOTTEST_C))), "Running hot, 150 °C");
    assert_eq!(said(Heat::Hot(Some(HOTTEST_C))).len(), LABEL_MAX, "the longest");
}

#[test]
fn no_number_the_word_does_not_hold() {
    assert_eq!(Heat::from_state(HOT | degrees(0)), Heat::Hot(None), "none read");
    assert_eq!(Heat::from_state(HOT | degrees(151)), Heat::Hot(None), "past the most believed");
    assert_eq!(Heat::from_state(HOT | degrees(255)), Heat::Hot(None));
    assert_eq!(Heat::from_state(HOT | degrees(150)), Heat::Hot(Some(150)));
    assert_eq!(Heat::from_state(HOT | degrees(1)), Heat::Hot(Some(1)));
    assert_eq!(
        Heat::from_state(HOT | degrees(92) | (1 << 40)),
        Heat::Hot(Some(92)),
        "only bits 32-39"
    );
}

#[test]
fn a_narrow_bar_gives_up_words_before_the_warning() {
    let fit = |most: usize| {
        move |h: Heat| {
            let mut buf = [0u8; LABEL_MAX];
            let n = fitted(h, |w: &[u8]| w.len() <= most, &mut buf);
            String::from_utf8(buf[..n].to_vec()).unwrap()
        }
    };
    let hot = Heat::Hot(Some(92));
    assert_eq!(fit(LABEL_MAX)(hot), "Running hot, 92 °C");
    assert_eq!(fit(17)(hot), "Running hot", "no room for the degrees");
    assert_eq!(fit(10)(hot), "Hot");
    assert_eq!(fit(2)(hot), "", "no room at all");
    assert_eq!(fit(10)(Heat::Hot(None)), "Hot");
    assert_eq!(fit(LABEL_MAX)(Heat::Cool), "");
}

#[test]
fn no_word_says_the_processor_is_slowed() {
    for h in [Heat::Hot(None), Heat::Hot(Some(92)), Heat::Hot(Some(HOTTEST_C))] {
        let s = said(h).to_lowercase();
        for word in ["slow", "throttl", "cool down", "processor", "cpu"] {
            assert!(!s.contains(word), "{s}: {word}");
        }
    }
}

/// Turned hot, the notice says what is true and what helps, once: never
/// that the processor is slowed, which NONOS does not do.
#[test]
fn turning_hot_puts_up_one_notice_that_claims_no_slowing() {
    use crate::heat_text::{says_hot, NOTICE};
    use crate::toast_state::toast::TOAST_TEXT_MAX;
    let words = core::str::from_utf8(NOTICE).unwrap();
    assert_eq!(words, "Running hot. Close heavy programs or let it cool");
    assert!(NOTICE.len() <= TOAST_TEXT_MAX, "cut in a toast");
    for claim in ["slow", "lower", "throttl", "performance", "reduc"] {
        assert!(!words.to_lowercase().contains(claim), "{words}: {claim}");
    }
    assert!(says_hot(None, true), "hot at its first reading");
    assert!(says_hot(Some(false), true), "turned hot");
    assert!(!says_hot(Some(true), true), "stays hot: once");
    assert!(!says_hot(Some(true), false));
    assert!(!says_hot(Some(false), false));
    assert!(!says_hot(None, false));
    let src = include_str!("../../../../capsule_desktop_shell/src/server/runner/refresh_clock.rs");
    let body = &src[src.find("fn hot_notice").expect("notice")..];
    let asked = body.find("if says_hot(ctx.readings.was_hot, hot)").expect("asked");
    let kept = body.find("ctx.readings.was_hot = Some(hot);").expect("kept");
    assert!(asked < kept, "the last reading is read before it is kept");
    assert!(body.contains("ctx.toasts.replace(NOTICE,"), "put up as one notice");
}
