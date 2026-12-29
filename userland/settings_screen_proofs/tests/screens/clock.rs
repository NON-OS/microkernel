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

//! A clock that cannot judge a certificate leaves Tor, Nym and secure
//! sites refused, each in words of its own. The Network page says it in one
//! place, and what to do: "Set the clock to use Tor, Nym and secure sites".
//! Its golden holds the page with the clock unset.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::text;
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::clock::{
    judge, note, said, Clock, CHECKED, FLOOR, NOT_FETCHED, SET_CLOCK, UNREAD,
};
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::note_wrap::note_w;

use crate::golden::check;

#[test]
fn the_page_reads_the_clock_as_the_links_judge_it() {
    assert_eq!(judge(0), Clock::Unset);
    assert_eq!(judge(20200615120000), Clock::Wrong);
    assert_eq!(judge(FLOOR - 1), Clock::Wrong);
    assert_eq!(judge(FLOOR), Clock::Right);
    assert_eq!(judge(20261224021000), Clock::Right);
}

#[test]
fn a_clock_that_is_not_right_says_what_to_do() {
    assert_eq!(SET_CLOCK, "Set the clock to use Tor, Nym and secure sites");
    for c in [Clock::Unset, Clock::Wrong] {
        let (value, tone, note) = said(c);
        assert!(tone == Tone::Warn, "{c:?}");
        assert_eq!(note, SET_CLOCK, "{c:?}");
        assert!(!value.chars().any(|ch| ch.is_ascii_digit()), "{value}");
    }
    assert!(said(Clock::Right) == ("Set", Tone::Ok, CHECKED));
    assert!(said(Clock::Unasked) == ("--", Tone::Idle, UNREAD));
}

/* net.ntp asks a time server on Direct alone (capsule_net_ntp), so on Tor
 * or Nym a right clock is the machine clock, and the row says the time was
 * not fetched; a clock that is not right still says what to do. */
#[test]
fn off_direct_a_right_clock_says_the_time_was_not_fetched() {
    assert_eq!(note(Clock::Right, false), NOT_FETCHED);
    assert_eq!(note(Clock::Right, true), CHECKED);
    for c in [Clock::Unset, Clock::Wrong] {
        assert_eq!(note(c, false), SET_CLOCK, "{c:?}");
        assert_eq!(note(c, true), SET_CLOCK, "{c:?}");
    }
    assert_eq!(note(Clock::Unasked, false), UNREAD);
    assert!(NOT_FETCHED.len() <= SET_CLOCK.len(), "fits where the longest note fits");
}

/// The floor each component holds the clock to, read from its source.
fn floor_in(rel: &str, name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let src = std::fs::read_to_string(&path).expect(rel);
    let head = format!("pub const {name}: u64 = ");
    let at = src.find(&head).expect(name);
    let rest = &src[at + head.len()..];
    rest[..rest.find(';').expect("end")].replace('_', "")
}

/*
 * The page says the clock is right only where every link would take it:
 * the same floor as net.nym and the browser, and the same day as net.anon,
 * which counts in seconds.
 */
#[test]
fn the_page_holds_the_clock_to_the_floor_the_links_hold_it_to() {
    let floor = FLOOR.to_string();
    assert_eq!(floor_in("../capsule_net_nym/src/directory_sync/clock.rs", "FLOOR"), floor);
    assert_eq!(floor_in("../capsule_browser/src/browser/fetch/tls/clock.rs", "FLOOR"), floor);
    assert_eq!(floor_in("../capsule_net_anon/src/manager/clock_rule.rs", "FLOOR_S"), "1767225600");
}

/// Every value the row can show fits the half of the row a value has, at
/// every text size. Called from the one test that changes the text size.
pub fn values_fit_at_every_text_size() {
    for step in 0..text_scale::step_count() {
        let s = crate::power::general(step);
        let half = note_w(s.win_w) / 2;
        let px = scale().font(TextRole::Body.px());
        for c in [Clock::Unasked, Clock::Unset, Clock::Wrong, Clock::Right] {
            let (v, _, _) = said(c);
            let w = text::width(v, px);
            assert!(w <= half, "text step {step}: {v:?} is {w} px, the value has {half}");
        }
    }
}

/// The Network page at the usual text with the clock unset, as it opens.
fn network_with_the_clock_unset() -> State {
    let mut s = crate::power::general(1);
    s.section = Section::Network;
    s.clock = Clock::Unset;
    s
}

/// The golden, checked from the one test that changes the text size.
pub fn matches_its_golden() {
    let s = network_with_the_clock_unset();
    check("settings_network_clock_unset", &crate::power::shot(&s));
}
