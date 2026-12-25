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

//! A keyboard and a mouse pulled out fifty times while a person types and
//! drags, and plugged back on the slots the controller gives back. The loop
//! runs as the driver runs it, a pass each millisecond: reads, reports,
//! repeats, the devices gone with a release owed, and the rescan that finds
//! the ports empty. Read as the input router reads the posts, every key
//! that went down has come up and every button let go after each pull,
//! nothing is posted once all is let go, and the heap holds no more after
//! the fiftieth cycle than after the first. Run again with the input queue
//! full in spells while dragging and at the moment of the pull, every
//! button still comes up.

use super::drain_endpoint::{drain_endpoint, Drained};
use super::rescan::Rescan;
use crate::descriptors::HidKind;
use crate::endpoints::{ep, posted};
use crate::enumerate::drop_port::drop_port;
use crate::enumerate::{HidEndpoint, Leaving};
use crate::live_bytes::live;
use crate::state::State;
use crate::xhci::interrupt::{clear, fail, queue};
use nonos_libc::{
    refuse_posts, reset, take_debug, INPUT_KIND_BUTTON_DOWN as BUTTON_DOWN,
    INPUT_KIND_BUTTON_UP as BUTTON_UP, INPUT_KIND_KEY_DOWN as KEY_DOWN,
    INPUT_KIND_KEY_UP as KEY_UP,
};
use std::collections::BTreeSet;

const CYCLES: u32 = 50;
const KBD_PORT: u8 = 1;
const MOUSE_PORT: u8 = 2;
const KBD_DCI: u8 = 3;
const MOUSE_DCI: u8 = 5;
/// A cycle's devices are dropped within this of the pull, or it fails.
const DROP_WITHIN_MS: u64 = 200;
/// How long the loop runs on once both are dropped, for a repeat to show.
const QUIET_MS: u64 = 1_000;
/// With the queue full in spells: one this long every SPELL_EVERY_MS.
const SPELL_POSTS: u64 = 6;
const SPELL_EVERY_MS: u64 = 61;

/// What the router holds from the posts it has read: keys and buttons down.
#[derive(Default)]
struct Held {
    keys: BTreeSet<u32>,
    buttons: BTreeSet<u32>,
}

impl Held {
    fn read(&mut self, posts: &[(u16, u32)]) {
        for &(kind, code) in posts {
            match kind {
                KEY_DOWN => drop(self.keys.insert(code)),
                KEY_UP => drop(self.keys.remove(&code)),
                BUTTON_DOWN => drop(self.buttons.insert(code)),
                BUTTON_UP => drop(self.buttons.remove(&code)),
                _ => {}
            }
        }
    }
}

/// A small generator, so each cycle types and drags its own way.
struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 >> 8
    }
}

/// A boot keyboard report: Shift or not, and up to three letters down.
fn typing(r: &mut Lcg) -> [u8; 8] {
    let mods = if r.next().is_multiple_of(3) { 0x02 } else { 0 };
    let mut rep = [mods, 0, 0, 0, 0, 0, 0, 0];
    for slot in rep[2..2 + (r.next() % 4) as usize].iter_mut() {
        *slot = 0x04 + (r.next() % 26) as u8;
    }
    rep
}

/// A boot mouse report: the left button held most of the time, the right
/// now and then, and a move on most reports.
fn dragging(r: &mut Lcg) -> [u8; 3] {
    let buttons =
        u8::from(!r.next().is_multiple_of(8)) | if r.next().is_multiple_of(5) { 2 } else { 0 };
    [buttons, (r.next() % 7) as u8, (r.next() % 5) as u8]
}

/// The driver's state across cycles, as its poll loop keeps it.
struct Driver {
    state: State,
    eps: Vec<HidEndpoint>,
    leaving: Leaving,
    buf: [u8; 64],
}

/// One cycle on the loop's own steps: plug, type and drag, pull at
/// `pull_at`, run until the rescan drops both, then run on quiet. `full`:
/// the queue is full in spells, and at the pull. Returns how many keys and
/// buttons were down at the pull, and the router's view at the end.
fn cycle(i: u32, drv: &mut Driver, full: bool) -> ((usize, usize), Held) {
    clear();
    let slots = (1 + (i % 2) as u8, 3 + (i % 3) as u8);
    drv.eps.push(ep(KBD_PORT, slots.0, KBD_DCI, HidKind::Keyboard));
    drv.eps.push(ep(MOUSE_PORT, slots.1, MOUSE_DCI, HidKind::Mouse));
    let mut r = Lcg(i.wrapping_mul(2_654_435_761) | 1);
    let pull_at = 40 + u64::from(i * 97 % 900);
    let mut ports = Rescan::new(0);
    let mut held = Held::default();
    let (mut dropped_at, mut at_pull) = (None, (0, 0));
    for t in 0..pull_at + DROP_WITHIN_MS + QUIET_MS {
        if t == pull_at {
            at_pull = (held.keys.len(), held.buttons.len());
            clear();
            fail(KBD_DCI);
            fail(MOUSE_DCI);
        }
        if t < pull_at {
            if t.is_multiple_of(23) {
                queue(KBD_DCI, &typing(&mut r));
            }
            queue(MOUSE_DCI, &dragging(&mut r));
        }
        if full && t.is_multiple_of(SPELL_EVERY_MS) {
            refuse_posts(SPELL_POSTS);
        }
        let mut d = Drained::default();
        for e in drv.eps.iter_mut() {
            d = d.with(drain_endpoint(&mut drv.state, e, &mut drv.buf, t));
        }
        if d.heard {
            ports.heard(t);
        }
        if d.failed {
            ports.failed();
        }
        drv.eps.iter_mut().for_each(|e| e.dev.tick(t));
        drv.leaving.let_go();
        held.read(&posted());
        if t >= pull_at && dropped_at.is_none() && ports.rescan(t) {
            assert_eq!(drop_port(&mut drv.eps, KBD_PORT, &mut drv.leaving), vec![slots.0]);
            if full {
                refuse_posts(1 + u64::from(i % 3));
            }
            assert_eq!(drop_port(&mut drv.eps, MOUSE_PORT, &mut drv.leaving), vec![slots.1]);
            refuse_posts(0);
            held.read(&posted());
            dropped_at = Some(t);
        }
        if t < pull_at {
            let _ = ports.rescan(t);
        }
    }
    let at = dropped_at.unwrap_or_else(|| panic!("cycle {i}: never dropped"));
    assert!(at <= pull_at + DROP_WITHIN_MS, "cycle {i}: dropped at {at}, pulled at {pull_at}");
    // Once all is let go, nothing more: no key repeats, no late release.
    drv.leaving.let_go();
    assert!(posted().is_empty(), "cycle {i}: posted after all was let go");
    let _ = take_debug();
    (at_pull, held)
}

fn driver() -> Driver {
    reset();
    Driver {
        state: State::new(),
        eps: Vec::with_capacity(4),
        leaving: Leaving::new(),
        buf: [0; 64],
    }
}

#[test]
fn fifty_pulls_while_typing_and_dragging_leave_nothing_down_or_kept() {
    let mut drv = driver();
    let (mut keys_down, mut buttons_down) = (0, 0);
    let mut after_first = None;
    for i in 0..CYCLES {
        let ((keys, buttons), held) = cycle(i, &mut drv, false);
        keys_down += usize::from(keys > 0);
        buttons_down += usize::from(buttons > 0);
        assert!(held.keys.is_empty(), "cycle {i}: keys still down {:?}", held.keys);
        assert!(held.buttons.is_empty(), "cycle {i}: buttons still down {:?}", held.buttons);
        assert!(drv.eps.is_empty(), "cycle {i}: an endpoint kept");
        match after_first {
            None => after_first = Some(live()),
            Some(base) => assert_eq!(live(), base, "cycle {i}: the heap grew"),
        }
    }
    // Most pulls caught a key or a button down, so each let-go was tried.
    assert!(keys_down >= 30, "{keys_down} pulls found a key down");
    assert!(buttons_down >= 30, "{buttons_down} pulls found a button down");
}

#[test]
fn fifty_pulls_with_the_queue_full_still_let_every_button_up() {
    let mut drv = driver();
    let mut buttons_down = 0;
    let mut after_first = None;
    for i in 0..CYCLES {
        let ((_, buttons), held) = cycle(i, &mut drv, true);
        buttons_down += usize::from(buttons > 0);
        assert!(held.buttons.is_empty(), "cycle {i}: buttons still down {:?}", held.buttons);
        assert!(drv.eps.is_empty(), "cycle {i}: an endpoint kept");
        match after_first {
            None => after_first = Some(live()),
            Some(base) => assert_eq!(live(), base, "cycle {i}: the heap grew"),
        }
    }
    assert!(buttons_down >= 30, "{buttons_down} pulls found a button down");
}

#[test]
fn a_queue_that_never_drains_keeps_at_most_the_last_eight_gone() {
    use crate::enumerate::leaving::LEAVING_MAX;
    let mut drv = driver();
    for slot in 1..=20u8 {
        drv.eps.push(ep(slot, slot, 3, HidKind::Mouse));
        drv.eps[0].dev.feed(&[0x01, 0, 0]);
        let _ = posted();
        refuse_posts(1);
        assert_eq!(drop_port(&mut drv.eps, slot, &mut drv.leaving), vec![slot]);
    }
    assert!(posted().is_empty(), "every release refused");
    let before = live();
    for _ in 0..1_000 {
        refuse_posts(u64::MAX);
        drv.leaving.let_go();
    }
    refuse_posts(0);
    assert_eq!(live(), before, "asking again keeps nothing");
    drv.leaving.let_go();
    assert_eq!(posted(), vec![(BUTTON_UP, 1); LEAVING_MAX], "the last eight let go");
    drv.leaving.let_go();
    assert!(posted().is_empty(), "and only once");
}
