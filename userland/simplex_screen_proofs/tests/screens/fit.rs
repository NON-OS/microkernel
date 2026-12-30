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

//! The window's text fitted to a width, measured as the window measures it.

use nonos_app_skeleton::measure_ttf;
use simplex_screen_proofs::model::says::KEYS;
use simplex_screen_proofs::ui::fit::{ellipsize, pack, wrap};
use simplex_screen_proofs::ui::metrics::{small_px, LIST_W, PAD};

#[test]
fn a_line_too_wide_is_cut_or_wrapped_within_its_width() {
    let text = "the train was late again so I will be there a little after seven";
    let cut = ellipsize(text, 14.0, 120);
    assert!(cut.ends_with("...") && cut.len() < text.len(), "{cut}");
    let lines = wrap(text, 14.0, 120);
    assert!(lines.len() > 1, "{lines:?}");
    assert_eq!(lines.join(" "), text, "nothing is lost");
}

#[test]
fn the_keys_at_the_foot_of_the_list_are_whole_on_every_width() {
    for max in (60..=LIST_W * 2).step_by(7) {
        let lines = pack(&KEYS, "  ", small_px(), max);
        for line in &lines {
            assert!(measure_ttf(line, small_px()).max(0) as u32 <= max, "{max}: {line}");
        }
        let fit = |k: &&str| measure_ttf(k, small_px()).max(0) as u32 <= max;
        if KEYS.iter().all(fit) {
            assert_eq!(
                lines.join("  "),
                KEYS.join("  "),
                "{max}: each key with its word, in order"
            );
        }
    }
    let at_list = pack(&KEYS, "  ", small_px(), LIST_W - 2 * PAD);
    assert!(at_list.len() > 1 && at_list.iter().all(|l| !l.contains("...")), "{at_list:?}");
}

/// The header's notice keeps what to do: every wait and failure the window
/// says there wraps whole within NOTICE_LINES lines on the narrowest pane a
/// half-width 1080p window leaves it, and a longer one is cut on its last.
#[test]
fn the_notice_is_wrapped_whole_on_a_half_width_window() {
    use simplex_screen_proofs::model::route::NO_ROUTE;
    use simplex_screen_proofs::model::says::{refused, CONNECTING, NO_ROOM};
    use simplex_screen_proofs::ui::paint_header::{notice_lines, NOTICE_LINES};
    let pane = 822 - LIST_W - 2 * PAD;
    for said in [NO_ROUTE, CONNECTING, NO_ROOM, &refused("errorAgent CMD PROHIBITED")] {
        let lines = notice_lines(said, pane);
        assert!(lines.len() <= NOTICE_LINES, "{said}: {lines:?}");
        assert_eq!(lines.join(" "), said, "nothing cut");
    }
    let long = NO_ROUTE.repeat(3);
    let lines = notice_lines(&long, pane);
    assert_eq!(lines.len(), NOTICE_LINES);
    assert!(lines[NOTICE_LINES - 1].ends_with("..."), "{lines:?}");
    for line in &lines {
        assert!(measure_ttf(line, small_px()).max(0) as u32 <= pane, "{line}");
    }
    assert!(notice_lines("", pane).is_empty(), "no notice takes no line");
}

/// The band under the header grows a line for each line of the notice
/// after its first, so a notice on three lines pushes the chat down.
#[test]
fn the_band_under_the_header_grows_with_the_notice() {
    use simplex_screen_proofs::ui::metrics::{Metrics, SMALL_LINE};
    use simplex_screen_proofs::ui::paint_header::notice_band;
    let m = Metrics::now();
    assert_eq!(notice_band(m, 0), notice_band(m, 1), "none or one line: the one band");
    assert_eq!(notice_band(m, 3), notice_band(m, 1) + 2 * m.px(SMALL_LINE));
}

/// The hint of a chat whose messages disappear says nothing the core does
/// not do: here the time counts from sending, there from reading, so it
/// names neither and only says that they go after their time.
#[test]
fn the_hint_of_disappearing_messages_claims_no_moment_it_starts() {
    use simplex_screen_proofs::ui::paint_chat::HINT_TIMED;
    assert!(HINT_TIMED.contains("disappears after its set time"), "{HINT_TIMED}");
    assert!(!HINT_TIMED.contains("read"), "the time counts from reading only on their side");
}
