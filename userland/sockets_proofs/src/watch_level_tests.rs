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

//! `observe_level`, the rule for a service that reads levels itself: every
//! rise in an asked-for direction, counted from the level WATCH saw, is
//! told exactly once, with no E_AGAIN needed to arm it again.

use std::collections::HashMap;

use crate::watch::table::{self, Armed, Ready, ERR, HUP, READ, WRITE};

type Watches = table::Watches<u32, 16>;

const TID: u32 = 900;

fn take_all(w: &mut Watches) -> Vec<Ready> {
    let mut out = [Ready { token: 0, bits: 0 }; 16];
    let (n, _) = w.take(TID, 16, &mut out);
    out[..n].to_vec()
}

#[test]
fn a_drain_then_a_byte_is_news_again() {
    let mut w = Watches::new();
    w.watch(1, READ, 1, TID, 0).unwrap();
    assert_eq!(w.observe_level(1, READ), Some(TID));
    assert_eq!(take_all(&mut w), vec![Ready { token: 1, bits: READ }]);
    // Still readable: no new rise, nothing told.
    assert_eq!(w.observe_level(1, READ), None);
    // Drained, then a byte: told again.
    assert_eq!(w.observe_level(1, 0), None);
    assert_eq!(w.observe_level(1, READ), Some(TID));
    assert_eq!(take_all(&mut w), vec![Ready { token: 1, bits: READ }]);
}

#[test]
fn a_level_already_there_at_watch_is_not_a_rise() {
    let mut w = Watches::new();
    assert_eq!(w.watch(1, READ | WRITE, 1, TID, WRITE), Ok(WRITE));
    assert_eq!(w.observe_level(1, WRITE), None);
    assert_eq!(w.observe_level(1, 0), None);
    assert_eq!(w.observe_level(1, WRITE), Some(TID));
    assert_eq!(take_all(&mut w), vec![Ready { token: 1, bits: WRITE }]);
}

#[test]
fn a_fall_in_a_direction_not_asked_for_arms_nothing() {
    let mut w = Watches::new();
    w.watch(1, READ, 1, TID, WRITE).unwrap();
    w.observe_level(1, 0);
    assert_eq!(w.observe_level(1, WRITE), None);
    assert_eq!(take_all(&mut w), vec![]);
}

/// Long random runs against the rule stated directly: told = rises in
/// interest since the last level, plus HUP or ERR once, whatever the
/// doorbells, losses and ARMs in between.
#[test]
fn every_rise_is_told_exactly_once() {
    for seed in 1..=300u64 {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        let mut w = Watches::new();
        let mut owed: HashMap<u32, u8> = HashMap::new();
        let mut last: HashMap<u32, (u8, u8, bool)> = HashMap::new();
        let mut out = [Ready { token: 0, bits: 0 }; 16];
        let mut outstanding: Option<(u64, bool)> = None;
        let tell = |owed: &mut HashMap<u32, u8>, got: &[Ready]| {
            for r in got {
                let k = r.token as u32;
                let o = owed.entry(k).or_default();
                assert_eq!(r.bits & !*o, 0, "seed {seed}: told {:#x} owed {:#x}", r.bits, *o);
                *o &= !r.bits;
            }
        };
        for _ in 0..500 {
            let k = next(4) as u32;
            match next(5) {
                0 => {
                    let interest = [READ, WRITE, READ | WRITE][next(3) as usize];
                    let level = next(16) as u8;
                    w.watch(k, interest, u64::from(k), TID, level).unwrap();
                    owed.insert(k, 0);
                    last.insert(k, (interest, level, level & (HUP | ERR) != 0));
                }
                1 | 2 => {
                    let level = next(16) as u8;
                    let due = w.observe_level(k, level);
                    if let Some((interest, prev, told)) = last.get_mut(&k) {
                        let mut fire = !*prev & level & *interest;
                        if level & (HUP | ERR) != 0 && !*told {
                            fire |= level & (HUP | ERR);
                            *told = true;
                        }
                        *prev = level;
                        *owed.get_mut(&k).unwrap() |= fire;
                        assert_eq!(due, (fire != 0 && outstanding.is_none()).then_some(TID));
                    } else {
                        assert_eq!(due, None);
                    }
                }
                3 => {
                    if outstanding.is_none() {
                        if let Some((seq, n, _)) = w.harvest(TID, 1 + next(3) as usize, &mut out) {
                            let lost = next(4) == 0;
                            outstanding = Some((seq, !lost));
                            if !lost {
                                tell(&mut owed, &out[..n]);
                            }
                        }
                    }
                }
                _ => {
                    if let Some((seq, got)) = outstanding.take() {
                        let want = if got { Armed::Acked } else { Armed::Resent };
                        assert_eq!(w.arm(TID, if got { seq } else { 0 }), want);
                        let (n, _) = w.take(TID, 16, &mut out);
                        tell(&mut owed, &out[..n]);
                    }
                }
            }
        }
        if let Some((seq, got)) = outstanding.take() {
            let _ = w.arm(TID, if got { seq } else { 0 });
        }
        let (n, _) = w.take(TID, 16, &mut out);
        tell(&mut owed, &out[..n]);
        for (k, o) in &owed {
            assert_eq!(*o, 0, "seed {seed}: key {k} still owed {o:#x}");
        }
    }
}
