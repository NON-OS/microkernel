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

//! The pacer (docs/nsh/nsh-v1-wire-pace.md): one frame a tick while
//! typing, ticks 15 to 25 ms apart, keys never lost or reordered, a paste
//! at once, and a keepalive every 15 to 20 s while nobody types.

use nsh_client::pace::{Pace, Pacer, IDLE_JITTER_MS, IDLE_MS, JITTER_MS, LINGER_MS, TICK_MS};
use nsh_wire::pad::SMALL_BODY;

/// Run the pacer from `from` to `to` ms with a fixed random stream; the
/// frames it gives, with their times.
fn run(p: &mut Pacer, from: u64, to: u64, keys: &[(u64, &[u8])]) -> Vec<(u64, Pace)> {
    let (mut out, mut r) = (Vec::new(), 1u32);
    for t in from..=to {
        keys.iter().filter(|k| k.0 == t).for_each(|k| p.key(k.1, t));
        r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        if let Some(f) = p.due(t, r >> 4) {
            out.push((t, f));
        }
    }
    out
}

#[test]
fn one_frame_a_tick_while_typing_and_none_after() {
    let mut p = Pacer::new(0, 0);
    let keys: Vec<(u64, &[u8])> = vec![(100, b"a"), (101, b"b"), (400, b"c")];
    let got = run(&mut p, 0, 400 + LINGER_MS + 2000, &keys);
    assert_eq!(got.first().map(|f| f.0), Some(100), "the first key starts the ticks");
    let gaps: Vec<u64> = got.windows(2).map(|w| w[1].0 - w[0].0).collect();
    assert!(gaps.iter().all(|g| (TICK_MS..=TICK_MS + JITTER_MS).contains(g)), "{gaps:?}");
    assert!(gaps.iter().any(|&g| g != gaps[0]), "the ticks are jittered");
    let last = got.last().unwrap().0;
    assert!(
        last < 400 + LINGER_MS + TICK_MS + JITTER_MS
            && last >= 400 + LINGER_MS - TICK_MS - JITTER_MS
    );
    let sent: Vec<u8> = got
        .iter()
        .filter_map(|f| if let Pace::Input(k) = &f.1 { Some(k.clone()) } else { None })
        .flatten()
        .collect();
    assert_eq!(sent, b"abc", "every key, in order, once");
}

#[test]
fn a_paste_goes_at_once() {
    let mut p = Pacer::new(0, 0);
    let paste = vec![b'x'; SMALL_BODY + 1];
    p.key(&paste, 10);
    assert_eq!(p.due(10, 0), Some(Pace::Input(paste)));
    let mut p = Pacer::new(0, 0);
    p.key(&vec![b'y'; SMALL_BODY], 10);
    assert_eq!(
        p.due(10, 0),
        Some(Pace::Input(vec![b'y'; SMALL_BODY])),
        "a tick holds a whole bucket"
    );
}

#[test]
fn a_quiet_session_sends_a_keepalive_every_fifteen_to_twenty_seconds() {
    let mut p = Pacer::new(0, 9);
    let got = run(&mut p, 0, 120_000, &[]);
    assert!(got.iter().all(|f| f.1 == Pace::Keepalive));
    assert!(got.len() >= 5, "{}", got.len());
    let gaps: Vec<u64> = got.windows(2).map(|w| w[1].0 - w[0].0).collect();
    assert!(gaps.iter().all(|g| (IDLE_MS..=IDLE_MS + IDLE_JITTER_MS).contains(g)), "{gaps:?}");
    assert!(got[0].0 >= IDLE_MS);
}

#[test]
fn closing_takes_every_held_key() {
    let mut p = Pacer::new(0, 0);
    p.key(b"ab", 5);
    assert!(p.holds_keys());
    assert_eq!(p.flush(), b"ab");
    assert!(!p.holds_keys());
}
