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

//! Ten minutes of recording from a full-speed USB microphone. The batch is
//! the driver's own (uac::timing), and the capture ring is its own
//! (ring.rs). The controller is played as driver.xhci0 answers OP_ISOCH_IN:
//! each call queues a batch; once ISOCH_DEPTH are queued, it first waits for
//! the oldest and answers with it; the device does not wait for a call that
//! comes late. The driver calls again as soon as a call returns. The client
//! reads on its frame tick until the ring is empty, on one busy core: off it
//! for up to 40 ms once a second and 70 ms once a minute, its frames up to
//! 9 ms late. The driver is held off that core as well, and loses nothing. Every frame the device sends carries its
//! number, so the client sees each frame once, in order, and none lost.

use crate::ring::Ring;
use crate::uac::timing;
use crate::wire::CHUNK;

const FULL: u8 = 1;
/// 48 kHz stereo, 16-bit: a frame, and the frames in a millisecond.
const FRAME: usize = 4;
const FRAMES_PER_MS: u32 = 48;
const TEN_MINUTES_MS: u64 = 10 * 60 * 1000;
const TICK_MS: u64 = 16;

/// A small generator, for the core's spells and the late frames.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (self.0 >> 33) % n.max(1)
    }
}

/// When a process on the busy core is off it: up to 40 ms once a second,
/// 70 ms once a minute.
struct Core {
    r: Lcg,
    next: u64,
    off_until: u64,
}

impl Core {
    fn new(seed: u64) -> Self {
        Self { r: Lcg(seed), next: 1_000, off_until: 0 }
    }

    fn runs(&mut self, now: u64) -> bool {
        if now >= self.next {
            let long = now % 60_000 < 1_000;
            self.off_until = now + if long { 70 } else { 10 + self.r.below(31) };
            self.next += 1_000;
        }
        now >= self.off_until
    }
}

/// driver.xhci0's depth: the batches an isoch ring holds.
const ISOCH_DEPTH: usize = 12;

/// The controller: the batches queued, oldest first, and when the last one
/// queued ends. Frames no batch was queued for are missed.
#[derive(Default)]
struct Controller {
    queued: std::collections::VecDeque<(u64, u64)>,
    queued_to: u64,
    missed_frames: u64,
}

impl Controller {
    /// A call at `now` for a batch of `ms`: when it returns, and the span of
    /// the batch it answers with, the oldest once the ring holds its depth.
    fn call(&mut self, now: u64, ms: u64) -> (u64, Option<(u64, u64)>) {
        let mut back = None;
        let mut now = now;
        if self.queued.len() == ISOCH_DEPTH {
            let (from, to) = self.queued.pop_front().expect("a batch");
            now = now.max(to);
            back = Some((from, to));
        }
        if self.queued_to != 0 && now > self.queued_to {
            self.missed_frames += (now - self.queued_to) * u64::from(FRAMES_PER_MS);
        }
        let start = now.max(self.queued_to);
        self.queued.push_back((start, start + ms));
        self.queued_to = start + ms;
        (now, back)
    }
}

/// One millisecond's packet: each frame its number, left, and its inverse,
/// right.
fn packet(ms: u64) -> Vec<u8> {
    let first = ms as u32 * FRAMES_PER_MS;
    (first..first + FRAMES_PER_MS)
        .flat_map(|f| {
            let n = f as u16;
            [n.to_le_bytes(), (!n).to_le_bytes()].concat()
        })
        .collect()
}

/// What the client heard: frames, frames lost by its count, the ring's own
/// count of what it dropped, and frames read out of turn.
#[derive(Default, Debug)]
struct Heard {
    frames: u64,
    lost: u64,
    overrun: u64,
    wrong: u64,
    next: Option<u16>,
}

impl Heard {
    fn take(&mut self, overrun: u32, bytes: &[u8]) {
        self.overrun += u64::from(overrun);
        for f in bytes.chunks_exact(FRAME) {
            let n = u16::from_le_bytes([f[0], f[1]]);
            if u16::from_le_bytes([f[2], f[3]]) != !n {
                self.wrong += 1;
            }
            if let Some(want) = self.next {
                self.lost += u64::from(n.wrapping_sub(want));
            }
            self.next = Some(n.wrapping_add(1));
            self.frames += 1;
        }
    }
}

/// Record for `ms`, the client on the busy core, and the driver too when
/// `driver_busy`.
fn record(ms: u64, driver_busy: bool) -> (Heard, u64) {
    let t = timing(FULL, 1, 192, 2).expect("a full-speed stereo microphone");
    let batch_ms = u64::from(t.packets);
    let mut ring = Ring::new(FRAME).sharing(usize::from(t.packet_bytes) + FRAME);
    let mut xhci = Controller::default();
    let (mut client, mut driver) = (Core::new(0x5eed), Core::new(0xd1));
    let mut r = Lcg(7);
    let (mut driver_free, mut next_tick) = (0, 0);
    let mut heard = Heard::default();
    for now in 0..ms {
        let driver_runs = !driver_busy || driver.runs(now);
        if driver_runs && now >= driver_free {
            let (back, span) = xhci.call(now, batch_ms);
            if let Some((from, to)) = span {
                for m in from..to {
                    ring.put_packet(&packet(m));
                }
            }
            driver_free = back;
        }
        if client.runs(now) && now >= next_tick {
            loop {
                let (overrun, bytes) = ring.take(CHUNK);
                let short = bytes.len() < CHUNK - CHUNK % FRAME;
                heard.take(overrun, &bytes);
                if short {
                    break;
                }
            }
            next_tick = now + TICK_MS + r.below(10);
        }
    }
    (heard, xhci.missed_frames)
}

#[test]
fn ten_minutes_recorded_on_a_busy_core_lose_no_frame() {
    for driver_busy in [false, true] {
        let (heard, missed) = record(TEN_MINUTES_MS, driver_busy);
        assert_eq!((heard.lost, heard.overrun, heard.wrong, missed), (0, 0, 0, 0), "{heard:?}");
        let want = (TEN_MINUTES_MS - 200) * u64::from(FRAMES_PER_MS);
        assert!(heard.frames >= want, "{} frames, {want} played", heard.frames);
    }
}

#[test]
fn the_depth_is_driver_xhci0s() {
    let flight = include_str!("../../capsule_driver_xhci/src/controller/isoch/flight.rs");
    assert!(flight.contains("pub const ISOCH_DEPTH: usize = 12;"));
    // The driver drops that many answers after a start, the batches of
    // before a stop among them.
    let stream = include_str!("../../capsule_driver_usb_mic/src/stream.rs");
    assert!(stream.contains("pub const XHCI_DEPTH: u8 = 12;"));
}
