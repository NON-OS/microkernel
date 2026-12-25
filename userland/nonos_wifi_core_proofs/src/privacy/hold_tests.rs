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

//! How long one step of the background scan holds the core: a busy air of
//! many networks on every channel of the world domain, swept a dwell a step.
//! On one core a key pressed during a scan waits at least that long; the
//! line it prints is what tools/kvm-host/radio-hold.sh reads.

use std::cell::Cell;
use std::time::Instant;

use nonos_wifi_core::regdom::{Band, PASSIVE_DWELL_MS, WORLD};
use nonos_wifi_core::softmac::scanner::Scanner;

use super::listen_tests::{beacon, Clock, Counting};

/// Networks on each channel of the air.
const PER_CHANNEL: u8 = 12;
const STEPS: usize = 4_000;

#[test]
fn hold_a_scan_step_on_a_busy_air() {
    let channels =
        [(Band::Ghz2, 1u8), (Band::Ghz2, 6), (Band::Ghz2, 11), (Band::Ghz5, 36), (Band::Ghz5, 149)];
    let mut air = Vec::new();
    for (c, &(band, ch)) in channels.iter().enumerate() {
        for n in 0..PER_CHANNEL {
            let name = format!("network-{c}-{n:02}");
            air.push((band, ch, beacon([2, 0xC0, 0, 0, c as u8, n], name.as_bytes(), ch)));
        }
    }
    let mut radio = Counting { air, queue: Vec::new(), tuned: 0, sent: 0 };
    let clock = Clock(Cell::new(0));
    let mut scanner = Scanner::new();
    let mut held = Vec::with_capacity(STEPS);
    for _ in 0..STEPS {
        let t = Instant::now();
        scanner.step(&mut radio, &clock, WORLD);
        held.push(t.elapsed().as_nanos() as u64);
        clock.0.set(clock.0.get() + u64::from(PASSIVE_DWELL_MS));
    }
    assert!(scanner.results().count() > usize::from(PER_CHANNEL), "it heard the busy air");
    held.sort_unstable();
    let at = |q: usize| held[(held.len() * q / 100).min(held.len() - 1)] / 1000;
    println!(
        "[HOLD] wifi_core background scan step over {} steps: p50 {} us, p99 {} us, max {} us",
        held.len(),
        at(50),
        at(99),
        held[held.len() - 1] / 1000
    );
}
