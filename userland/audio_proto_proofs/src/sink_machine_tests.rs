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

//! The server's choice of the fixed sink: each registered one is asked in
//! order, the first that plays is taken, and a machine where none plays
//! keeps the first that answered, whose status says why. One that does not
//! answer is a driver on its way out, and is passed over until the last try.

use crate::sink_choose::{choose, SINKS, SINK_LINES};

#[test]
fn the_sinks_are_hda_then_ac97() {
    assert_eq!(SINKS, ["driver.hda0", "driver.ac97_0"]);
}

// The boot line names the sink chosen.
#[test]
fn each_sink_s_line_names_it() {
    for (sink, line) in SINKS.iter().zip(SINK_LINES) {
        assert_eq!(line, format!("[AUDIO] output {sink}\n"));
    }
}

#[test]
fn a_lone_sink_that_answers_is_taken_either_way() {
    for last in [false, true] {
        assert_eq!(choose([true, false], |_| Some(true), last), Some(0));
        assert_eq!(choose([false, true], |_| Some(false), last), Some(1));
    }
}

/*
 * driver.hda0 on a machine with no HD Audio: the kernel spawned it, it said
 * no controller was present, and its name was still registered as the
 * server looked, so the server played through a driver that was gone. One
 * that does not answer is asked again a try later; only the last try keeps
 * it, as the server did before, for a driver slow to answer.
 */
#[test]
fn a_sink_that_does_not_answer_is_asked_again() {
    assert_eq!(choose([true, false], |_| None, false), None);
    assert_eq!(choose([true, true], |_| None, false), None);
    assert_eq!(choose([true, false], |_| None, true), Some(0));
    assert_eq!(choose([false, true], |_| None, true), Some(1));
}

#[test]
fn no_sink_is_none() {
    assert_eq!(choose([false, false], |_| Some(true), true), None);
}

// An HD Audio controller that cannot play (HDMI only, a laptop for SOF)
// must not hide a working AC'97 beside it.
#[test]
fn with_both_the_first_that_plays_is_taken() {
    assert_eq!(choose([true, true], |i| Some(i == 1), false), Some(1));
    let mut asked = Vec::new();
    let first = |i| {
        asked.push(i);
        Some(true)
    };
    assert_eq!(choose([true, true], first, false), Some(0));
    assert_eq!(asked, vec![0], "the second is not asked once the first plays");
}

#[test]
fn with_both_and_neither_playing_the_first_that_answered_keeps_its_say() {
    assert_eq!(choose([true, true], |_| Some(false), false), Some(0));
    // The first gone quiet, the second's say is kept.
    assert_eq!(choose([true, true], |i| (i == 1).then_some(false), false), Some(1));
}

const LOOKUP: &str = include_str!("../../capsule_audio/src/sink/lookup.rs");
const CLIENT: &str = include_str!("../../capsule_audio/src/sink/client.rs");

// The server asks again for about two seconds, and keeps a quiet sink only
// at its last try; what a driver said reaches `choose` as it said it.
#[test]
fn the_server_passes_a_quiet_sink_over_until_its_last_try() {
    assert!(LOOKUP.contains("let last = tries + 1 == LOOKUP_RETRIES;"));
    assert!(LOOKUP.contains("|i| ports[i].and_then(&said), last)?;"));
    assert!(CLIENT.contains("let fixed = fixed(said_at);"));
    assert!(CLIENT.contains("status_at(port, 0).map(|(verdict, _)| verdict == OUTPUT_READY)"));
}
