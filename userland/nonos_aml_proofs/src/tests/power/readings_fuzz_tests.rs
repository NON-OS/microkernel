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

//! The battery and charger readings from the driver side, with values no
//! battery or charger has: seeded _BIF, _BIX, _BST and _PSR answers of
//! every width and kind, and thermal zones at any temperature, through the
//! parsers, capsule_acpi's fold into the word, the steady rate's hold, the
//! kernel's mask, and the bar, the tooltip and About. Whatever firmware
//! answers, the word keeps to its bits, a percent is one some battery gave,
//! a time is given only for one battery moving, and nothing a person reads
//! is a number the firmware did not stand behind. The low and critical
//! checks (power/levels.rs) are not run here.

use super::about_battery::rows;
use super::battery_text::{
    bar_label, battery_low, battery_spoken, label, Ac, Battery as Said, TimeLeft, LABEL_MAX,
    SPOKEN_MAX,
};
use super::heat::{heat, DEGREES_SHIFT, HOT, HOTTEST_C};
use super::power_report as k;
use super::state::{Battery, Power};
use super::steady::{hold, Steady, STEADY_MS};
use super::word::{word, CALCULATING, IMPOSSIBLE, MINUTES_KNOWN, UNKNOWN_PERCENT};
use crate::object::Object;
use crate::power::{
    online, parse_bif, parse_bix, parse_bst, percent, BatteryInfo, BatteryStatus, MOST,
};
use crate::thermal::{Verdict, Watch};

const SEEDS: u64 = 20_000;

/// xorshift64, so a failure names a seed that reproduces it.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }

    /// A reading as firmware may give it: mostly honest, else at or past
    /// the most a battery has, unknown, a negative 32-bit number, past 32
    /// bits, zero, or anything.
    fn value(&mut self, honest: u64) -> Object {
        const ODD: [u64; 9] = [
            0,
            1,
            1_000_000,
            1_000_001,
            0x7FFF_FFFF,
            0x8000_0000,
            0xFFFF_FFFE,
            0xFFFF_FFFF,
            (-1500i32) as u32 as u64,
        ];
        Object::Integer(match self.below(64) {
            0..=57 => honest,
            58 => self.next(),
            59 => 1 << 32 | honest,
            60 => u64::MAX,
            _ => ODD[self.below(ODD.len() as u64) as usize],
        })
    }

    fn stranger(&mut self) -> Object {
        match self.below(6) {
            0 => Object::string(b"4800"),
            1 => Object::buffer(vec![0xFF; 9]),
            2 => Object::package(vec![Object::Integer(1)]),
            3 => Object::Uninit,
            4 => Object::package(Vec::new()),
            _ => Object::Integer(1 << 40),
        }
    }

    /// The package, sometimes cut, grown, with an element of another kind,
    /// nested, or not a package at all.
    fn package(&mut self, mut e: Vec<Object>) -> Object {
        match self.below(16) {
            0 if !e.is_empty() => {
                let i = self.below(e.len() as u64) as usize;
                e[i] = self.stranger();
            }
            1 => e.truncate(self.below(e.len() as u64 + 1) as usize),
            2 => e.push(self.stranger()),
            3 => return Object::package(vec![Object::package(e)]),
            4 => return self.stranger(),
            _ => {}
        }
        Object::package(e)
    }
}

fn text(r: &mut Rng) -> Object {
    let n = [0, 7, 90][r.below(3) as usize];
    Object::string(&(0..n).map(|i| b'A' + (i % 26) as u8).collect::<Vec<u8>>())
}

/// _BIF's integers, or _BIX's with its revision, cycle count and sampling
/// fields, then the four strings.
fn info(r: &mut Rng) -> Object {
    let unit = r.below(2);
    let honest = [unit, 50_000, 45_000, 1, 11_400, 5_000, 2_000, 1, 1];
    let mut e: Vec<Object> = Vec::new();
    let bix = r.below(2) == 0;
    if bix {
        e.push(Object::Integer(1));
    }
    e.extend(honest.iter().map(|v| r.value(*v)));
    if bix {
        e.insert(8, r.value(300));
        e.extend((0..6).map(|_| r.value(100)));
    }
    e.extend((0..4).map(|_| text(r)));
    r.package(e)
}

fn status(r: &mut Rng) -> Object {
    let state = [0, 1, 2, 3, 4, 5, 6, 7, 0x10, 0xFFFF_FFF1][r.below(10) as usize];
    let e = vec![Object::Integer(state), r.value(15_000), r.value(22_500), r.value(11_400)];
    r.package(e)
}

fn battery(r: &mut Rng, id: u32) -> Battery {
    let (present, unread) = match r.below(6) {
        0 => (false, false),
        1 => (false, true),
        _ => (true, false),
    };
    let o = info(r);
    let i = if r.below(2) == 0 { parse_bix(&o) } else { parse_bif(&o) };
    let i = i.or_else(|| parse_bix(&o)).or_else(|| parse_bif(&o));
    let s = parse_bst(&status(r));
    let read = present || (unread && r.below(2) == 0);
    Battery {
        id,
        present,
        unread,
        info: i.filter(|_| read),
        status: s.filter(|_| read),
        told: 0,
        unread_said: 0,
    }
}

fn zone(r: &mut Rng) -> Watch {
    const TEMPS: [i32; 8] = [i32::MIN, -273_150, 0, 499, 45_000, 150_499, 150_500, i32::MAX];
    let temp = match r.below(3) {
        0 => None,
        1 => Some(TEMPS[r.below(8) as usize]),
        _ => Some(r.next() as i32),
    };
    let bit = |r: &mut Rng| r.below(3) == 0;
    Watch {
        temp,
        unread: bit(r),
        verdict: Verdict { critical: bit(r), hot: bit(r), passive: bit(r), active: Vec::new() },
        critical_at: None,
        critical: bit(r),
    }
}

fn machine(r: &mut Rng) -> (Power, Vec<Watch>) {
    let batteries = (0..r.below(4) as u32).map(|i| battery(r, i + 1)).collect();
    let adapters = (0..r.below(3) as u32)
        .map(|i| {
            let psr = if r.below(3) == 0 {
                r.stranger()
            } else {
                let on = r.below(2);
                r.value(on)
            };
            (10 + i, online(&psr))
        })
        .collect();
    let zones: Vec<Watch> = (0..r.below(3)).map(|_| zone(r)).collect();
    (Power { batteries, adapters, heat: heat(&zones), ..Power::default() }, zones)
}

/// The batteries the word counts, and whether each charges or discharges.
fn counted(p: &Power) -> impl Iterator<Item = &Battery> {
    p.batteries.iter().filter(|b| b.present || b.unread)
}

fn moving(p: &Power) -> Option<(bool, u32)> {
    let mut m = p.batteries.iter().filter_map(|b| b.status.as_ref());
    let mut m = m.by_ref().filter(|s| s.charging || s.discharging);
    let s = m.next()?;
    if m.next().is_some() {
        return None;
    }
    Some((s.charging, s.rate.filter(|r| *r > 0)?))
}

fn said(rc: i64) -> (String, String, String, [Vec<u8>; 3]) {
    let (b, ac, t) = (Said::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc));
    let mut l = [0u8; LABEL_MAX];
    let n = label(b, &mut l);
    let label = String::from_utf8(l[..n].to_vec()).unwrap();
    let n = bar_label(b, ac, t, &mut l);
    let bar = String::from_utf8(l[..n].to_vec()).unwrap();
    let mut s = [0u8; SPOKEN_MAX];
    let n = battery_spoken(b, ac, t, &mut s);
    let spoken = String::from_utf8(s[..n].to_vec()).unwrap();
    let mut pct = [0u8; 4];
    let about = rows(rc, &mut pct).map(<[u8]>::to_vec);
    (label, bar, spoken, about)
}

fn check(seed: u64, (p, zones): (&Power, &[Watch]), w: u64, sent: u64) {
    let at = || format!("seed {seed}: {w:#x} sent {sent:#x}");
    assert_eq!(sent & !k::KNOWN_BITS, 0, "the kernel takes every bit, {}", at());
    let pc = w & 0xFF;
    assert!(pc <= 100 || pc == UNKNOWN_PERCENT, "{}", at());
    assert_eq!(w & k::BATTERY_PRESENT != 0, counted(p).next().is_some(), "{}", at());
    let gave: Vec<u64> = counted(p)
        .filter_map(|b| percent(b.info.as_ref()?, b.status.as_ref()?))
        .map(u64::from)
        .collect();
    let past = counted(p).any(|b| {
        let (Some(i), Some(s)) = (&b.info, &b.status) else { return false };
        let read = [i.design_capacity, i.last_full, i.warning, i.low, s.remaining, s.rate];
        read.into_iter().flatten().any(|v| v > MOST)
    });
    assert_eq!(w & IMPOSSIBLE != 0, past, "a value no battery has is said so, {}", at());
    if w & IMPOSSIBLE != 0 {
        assert_eq!(pc, UNKNOWN_PERCENT, "no percent, {}", at());
        assert_eq!(w & (MINUTES_KNOWN | CALCULATING), 0, "no time, {}", at());
    } else if pc <= 100 {
        let (lo, hi) = (gave.iter().min().copied(), gave.iter().max().copied());
        assert!(lo.is_some_and(|lo| lo <= pc) && hi.is_some_and(|hi| pc <= hi), "{}", at());
    } else {
        assert!(gave.is_empty(), "a percent given was lost, {}", at());
    }
    if w & MINUTES_KNOWN != 0 {
        let read_moving = counted(p)
            .filter_map(|b| b.status.as_ref())
            .filter(|s| s.charging || s.discharging)
            .count();
        assert_eq!(read_moving, 1, "a time for one battery moving, {}", at());
    }
    let calculating = sent & (MINUTES_KNOWN | CALCULATING) == CALCULATING;
    assert!(!calculating || w & MINUTES_KNOWN != 0, "only a time held back, {}", at());
    let h = sent & (HOT | 0xFF << DEGREES_SHIFT);
    let marked = zones.iter().filter(|z| {
        let v = &z.verdict;
        v.passive || v.hot || v.critical || z.critical
    });
    let read = marked.clone().filter(|z| !z.unread).filter_map(|z| z.temp);
    let whole = read.map(|mc| (i64::from(mc) + 500).div_euclid(1000));
    let hottest = whole.filter(|c| (1..=i64::from(HOTTEST_C)).contains(c)).max();
    let want = hottest.map_or(0, |c| (c as u64) << DEGREES_SHIFT);
    let want = if marked.count() > 0 { HOT | want } else { 0 };
    assert_eq!(h, want, "the heat as the zones read, {}", at());
    let c = (h >> DEGREES_SHIFT) & 0xFF;
    assert!(c <= HOTTEST_C as u64 && (c == 0 || h & HOT != 0), "{}", at());
    let rc = sent as i64;
    let b = Said::from_state(rc);
    let (label, bar, spoken, about) = said(rc);
    match b {
        Said::Percent(n) | Said::Charging(n) => {
            assert_eq!(u64::from(n), pc, "{}", at());
            assert!(label.starts_with(&format!("{n}%")), "{label}, {}", at());
            assert_eq!(about[0], format!("{n}%").into_bytes(), "{}", at());
        }
        Said::Impossible | Said::Unavailable => {
            assert!(!label.contains('%') && !spoken.contains('%'), "{spoken}, {}", at());
            assert_eq!(about[0], b"unknown", "{}", at());
            assert!(!battery_low(b, Ac::from_state(rc)), "never low, {}", at());
        }
        Said::None => assert_eq!(w & k::BATTERY_PRESENT, 0, "{}", at()),
    }
    assert!(bar.starts_with(&label) && !spoken.is_empty(), "{bar} / {spoken}, {}", at());
    assert!(b != Said::Impossible || TimeLeft::from_state(rc) == TimeLeft::Idle, "{}", at());
}

#[test]
fn readings_no_battery_has_keep_every_word_true() {
    let (mut impossible, mut percents, mut times, mut shown, mut hot) = (0, 0, 0, 0, 0);
    for seed in 0..SEEDS {
        let r = &mut Rng::new(seed ^ 0xBA77);
        let (p, zones) = machine(r);
        let w = word(&p);
        assert_eq!(word(&p), w, "seed {seed}: the fold is pure");
        let mut rate = Steady::default();
        let mut sent = w;
        for minute in 0..=r.below(4) {
            rate.seen(moving(&p), minute * STEADY_MS / 2);
            sent = hold(w, rate.held);
        }
        check(seed, (&p, &zones), w, sent);
        impossible += usize::from(w & IMPOSSIBLE != 0);
        percents += usize::from(w & 0xFF <= 100);
        times += usize::from(w & MINUTES_KNOWN != 0);
        shown += usize::from(sent & MINUTES_KNOWN != 0);
        hot += usize::from(w & HOT != 0);
    }
    let floor = SEEDS as usize / 50;
    for (n, what) in [
        (impossible, "impossible"),
        (percents, "percent"),
        (times, "time"),
        (shown, "shown time"),
        (hot, "hot"),
    ] {
        assert!(n >= floor, "only {n} words with a {what}");
    }
}

/// Two batteries draining, one whose information firmware would not give:
/// both move, so no time is given, and the bar says the charge alone, not
/// a "Calculating" the rate of two could never end.
#[test]
fn a_battery_unread_beside_one_draining_gives_no_time() {
    let s = BatteryStatus {
        discharging: true,
        rate: Some(15_000),
        remaining: Some(22_500),
        ..Default::default()
    };
    let i = BatteryInfo {
        design_capacity: Some(50_000),
        last_full: Some(45_000),
        ..Default::default()
    };
    let one = |id, info| Battery {
        id,
        present: true,
        unread: false,
        info,
        status: Some(s),
        told: 0,
        unread_said: 0,
    };
    let p = Power {
        batteries: vec![one(1, Some(i)), one(2, None)],
        adapters: vec![(10, Some(false))],
        ..Power::default()
    };
    let mut rate = Steady::default();
    let mut sent = 0;
    for minute in 0..4 {
        rate.seen(moving(&p), minute * STEADY_MS);
        sent = hold(word(&p), rate.held);
    }
    assert_eq!(sent & (MINUTES_KNOWN | CALCULATING), 0, "{sent:#x}");
    assert_eq!(TimeLeft::from_state(sent as i64), TimeLeft::EmptyUnknown);
    let (label, bar, _, _) = said(sent as i64);
    assert_eq!((label.as_str(), bar.as_str()), ("50%", "50%"));
}
