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

//! The audio server on one core, for minutes of playback: its pump and its
//! sink client from capsule source, the run loop's order of receive, tidy
//! and step as server/run.rs keeps it, and a player that feeds a period at
//! a time on its frame tick until the server says its queue is full, as
//! capsule_audio_player's transport does. The drivers are the sim's, each
//! with its own driver's queue and drained at 48 kHz. The core is shared:
//! now and then the server does not run for tens of milliseconds while
//! another process has it. Every sample the player sends is non-zero, so a
//! millisecond of silence the device plays once sound began is a gap the
//! listener hears.

use super::pump::{self, PumpState};
use super::pump_rule::rechoose_now;
use super::refuse_rule::feed_status;
use super::streams::StreamTable;
use crate::mark;
use crate::sim::{self, Plug, HDA, USB};
use crate::sink::Sink;
use crate::volume::{gain, scale};
use nonos_audio_proto::{MasterVolume, E_AGAIN, E_OK, OUTPUT_NOT_ANSWERING};

const OWNER: u32 = 7;
/// server/run.rs: the receive's timeout, and the tidy tick.
const RECV_TIMEOUT_MS: u64 = 5;
const REAP_GAP_MS: u64 = 2_000;
/// The player's frame, and the most a frame comes late on a busy core.
const TICK_MS: u64 = 16;
const TICK_LATE_MS: u64 = 9;
/// The player's feed: a period, FEED_FRAMES stereo frames.
const CHUNK: usize = 2048;
/// The sample the player sends.
const SOUND: i16 = 1000;
const TEN_MINUTES_MS: u64 = 10 * 60 * 1000;

/// The server's state between receives, as server/run.rs holds it.
struct Server {
    sink: Sink,
    table: StreamTable,
    pump: PumpState,
    last_reap: u64,
    stream: u32,
}

impl Server {
    fn new() -> Self {
        let sink = Sink::resolve().expect("a sink");
        let mut table = StreamTable::new();
        let stream = table.open(OWNER).expect("a stream");
        Self { sink, table, pump: PumpState::new(), last_reap: 0, stream }
    }

    /// What run.rs does after every receive: the output chosen again on the
    /// tidy tick, or at once when the driver said it lost its device.
    fn after_recv(&mut self) {
        let now = sim::now();
        if rechoose_now(now - self.last_reap >= REAP_GAP_MS, self.pump.take_lost()) {
            self.last_reap = now;
            if self.sink.rechoose() {
                self.pump.moved();
            }
        }
    }

    /// One OP_FEED_PCM, as ops::stream_feed answers it.
    fn feed(&mut self, s: &[i16]) -> i32 {
        self.after_recv();
        let ring = self.table.feed(self.stream, OWNER, s);
        let sink = &self.sink;
        let status = feed_status(ring, self.pump.running, || {
            sink.output_status(0).map_or(OUTPUT_NOT_ANSWERING, |(code, _)| code)
        });
        if status == E_OK {
            pump::step(&mut self.pump, &mut self.table, &self.sink, sim::now());
        }
        status
    }

    /// A receive that timed out: the pump steps.
    fn idle(&mut self) {
        self.after_recv();
        pump::step(&mut self.pump, &mut self.table, &self.sink, sim::now());
    }
}

/// A small generator, for the core's spells and the late frames.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (self.0 >> 33) % n.max(1)
    }
}

/// What the player saw: feeds the server refused with something other
/// than a full queue.
#[derive(Default, Debug)]
struct Player {
    refused: Vec<(u64, i32)>,
}

/// Run the server and the player until `until`. `busy`: the core is taken
/// from the server for up to 40 ms once a second, and for 70 ms once a
/// minute; the player's frames come up to TICK_LATE_MS late.
fn run(srv: &mut Server, player: &mut Player, until: u64, busy: bool, at: &mut impl FnMut(u64)) {
    let chunk = vec![SOUND; CHUNK];
    let mut r = Lcg(0x5eed);
    let mut next_tick = sim::now();
    let mut next_spell = sim::now() + 1_000;
    while sim::now() < until {
        at(sim::now());
        if busy && sim::now() >= next_spell {
            let long = sim::now() % 60_000 < 1_000;
            sim::advance(if long { 70 } else { 10 + r.below(31) });
            next_spell += 1_000;
            continue;
        }
        if next_tick <= sim::now() + RECV_TIMEOUT_MS {
            sim::advance(next_tick.saturating_sub(sim::now()));
            loop {
                match srv.feed(&chunk) {
                    E_OK => {}
                    E_AGAIN => break,
                    other => {
                        player.refused.push((sim::now(), other));
                        break;
                    }
                }
            }
            next_tick += TICK_MS + if busy { r.below(TICK_LATE_MS + 1) } else { 0 };
        } else {
            sim::advance(RECV_TIMEOUT_MS);
            srv.idle();
        }
    }
}

/// Silent milliseconds a device played after its first sound.
fn gaps(port: u32) -> (u64, u64, u64) {
    sim::with(port, |d| {
        let first = d.played.chunks(96).position(|c| c[0] != 0).unwrap_or(0);
        let gaps = d.played[first * 96..].chunks(96).filter(|c| c.iter().all(|&s| s == 0)).count();
        (gaps as u64, d.underruns, d.played_ms)
    })
}

/// The first millisecond after `from` at which `port` played, by the
/// played count sampled each pass.
struct Resumed {
    from: u64,
    port: u32,
    count: u64,
    at: Option<u64>,
}

impl Resumed {
    fn watch(&mut self, now: u64) {
        let played = sim::with(self.port, |d| d.played_ms);
        if now >= self.from && self.at.is_none() && played > self.count {
            self.at = Some(now);
        }
        if now < self.from {
            self.count = played;
        }
    }
}

const BACK_TO_HDA: &str = "[AUDIO] the USB audio device is gone; sound plays through driver.hda0\n";
const TO_USB: &str = "[AUDIO] a USB audio device is ready; sound plays through driver.usb_audio0\n";

#[test]
fn ten_minutes_on_hd_audio_on_a_busy_core() {
    sim::reset(false);
    let mut srv = Server::new();
    sim::with(HDA, |d| d.keep = true);
    let mut player = Player::default();
    run(&mut srv, &mut player, TEN_MINUTES_MS, true, &mut |_| {});
    let (gaps, underruns, played) = gaps(HDA);
    assert_eq!((gaps, underruns), (0, 0), "silent ms and underruns in ten minutes");
    assert!(played >= TEN_MINUTES_MS - 100, "played {played} ms");
    assert!(player.refused.is_empty(), "{:?}", player.refused);
}

#[test]
fn ten_minutes_on_usb_on_a_busy_core() {
    sim::reset(true);
    let mut srv = Server::new();
    sim::with(USB, |d| d.keep = true);
    let mut player = Player::default();
    run(&mut srv, &mut player, 3_000, false, &mut |_| {});
    assert!(mark::take().iter().any(|l| l == TO_USB), "moved to the USB device");
    run(&mut srv, &mut player, TEN_MINUTES_MS, true, &mut |_| {});
    let (gaps, underruns, played) = gaps(USB);
    assert_eq!((gaps, underruns), (0, 0), "silent ms and underruns in ten minutes");
    assert!(played >= TEN_MINUTES_MS - 2_100, "played {played} ms");
    assert!(player.refused.is_empty(), "{:?}", player.refused);
}

/// Play on the USB device, pull it at 5 s as `how`, and play on to 10 s:
/// when HD Audio played again, what the player was told, and what was said.
/// The 5 s after the pull take no more calls to the drivers than the 5 s
/// before it, so nothing spins on the gone device.
fn pull(how: Plug) -> (u64, Player, Vec<String>) {
    sim::reset(true);
    let mut srv = Server::new();
    let mut player = Player::default();
    run(&mut srv, &mut player, 5_000, false, &mut |_| {});
    assert!(sim::with(USB, |d| d.running), "playing on the USB device");
    let _ = mark::take();
    let before = sim::calls();
    sim::plug(how);
    let mut back = Resumed { from: 5_000, port: HDA, count: 0, at: None };
    back.count = sim::with(HDA, |d| d.played_ms);
    run(&mut srv, &mut player, 10_000, false, &mut |now| back.watch(now));
    let at = back.at.expect("HD Audio plays again");
    let after = sim::calls() - before;
    assert!(after <= before, "{after} calls after the pull, {before} before");
    (at - 5_000, player, mark::take())
}

#[test]
fn a_usb_device_pulled_mid_play_moves_to_hd_audio_at_once() {
    let (gap, player, said) = pull(Plug::Out);
    assert!(gap <= 50, "HD Audio played {gap} ms after the pull");
    assert!(said.iter().any(|l| l == BACK_TO_HDA), "said why: {said:?}");
    assert!(player.refused.is_empty(), "the player kept playing: {:?}", player.refused);
}

#[test]
fn a_usb_driver_that_stops_answering_costs_one_call_timeout() {
    let (gap, player, said) = pull(Plug::Wedged);
    assert!(gap <= sim::CALL_TIMEOUT_MS + 50, "HD Audio played {gap} ms after the pull");
    assert!(said.iter().any(|l| l == BACK_TO_HDA), "said why: {said:?}");
    assert!(player.refused.is_empty(), "the player kept playing: {:?}", player.refused);
}

#[test]
fn the_master_volume_holds_across_every_move() {
    sim::reset(true);
    let mut srv = Server::new();
    let thirty = MasterVolume { level: 30, muted: false };
    srv.pump.set_volume(thirty);
    sim::with(HDA, |d| d.keep = true);
    sim::with(USB, |d| d.keep = true);
    let mut player = Player::default();
    // HD Audio first, then the USB device, then back when it is pulled,
    // then the USB device again once it is plugged back.
    run(&mut srv, &mut player, 5_000, false, &mut |_| {});
    sim::plug(Plug::Out);
    run(&mut srv, &mut player, 8_000, false, &mut |_| {});
    sim::plug(Plug::In);
    run(&mut srv, &mut player, 12_000, false, &mut |_| {});
    let said = mark::take();
    assert_eq!(said.iter().filter(|l| *l == TO_USB).count(), 2, "{said:?}");
    assert!(said.iter().any(|l| l == BACK_TO_HDA), "{said:?}");
    let want = scale(SOUND, gain(thirty));
    for port in [HDA, USB] {
        sim::with(port, |d| {
            let loud: Vec<i16> = d.played.iter().copied().filter(|&s| s != 0).collect();
            assert!(loud.len() > 96 * 1_000, "port {port:#x} played {} samples", loud.len());
            assert!(loud.iter().all(|&s| s == want), "port {port:#x} played other than {want}");
        });
    }
    assert_eq!(srv.pump.volume(), thirty);
}

#[test]
fn the_sims_queues_are_the_drivers() {
    let hda = include_str!("../../../capsule_driver_hda/src/audio/queue.rs");
    assert!(hda.contains("pub const QUEUE_BYTES: usize = 0x1_0000;"));
    assert_eq!(sim::HDA_QUEUE_BYTES, 0x1_0000);
    let usb = include_str!("../../../capsule_driver_usb_audio/src/serve/queue.rs");
    assert!(usb.contains("pub const QUEUE_BYTES: usize = 32 * 1024;"));
    assert_eq!(sim::USB_QUEUE_BYTES, 32 * 1024);
}
