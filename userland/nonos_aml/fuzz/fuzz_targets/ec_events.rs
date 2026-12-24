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

//! The EC's event queue under any burst and any EC. An EC that answers as
//! ACPI says holds up to 300 events, and the clock moves between passes as
//! the input says: each pass takes at most 32, says there is more exactly
//! when it stopped there with an event left, and the events come out in
//! the order the EC holds them, none dropped and none twice; every one
//! comes out, unless the storm bound calls the EC a flood, which stops a
//! pass at once. An EC that answers anything, its status and data bytes
//! the input's, some reads refused and its buffers stuck: no pass panics,
//! takes more than 32, or sleeps longer waiting than its queries' bounded
//! transactions allow, and none says there is more past a flood or short
//! of 32.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::ec::{drain, EcPorts, MAX_QUERIES, OBF, QR_EC, SCI_EVT, TRANSACTION_MS};
use nonos_aml::events::{EventIo, Storms};
use std::collections::VecDeque;

const PORTS: EcPorts = EcPorts { data: 0x62, command: 0x66 };

/// An EC as ACPI 6.5, 12.3 has it: QR_EC puts the next event in its
/// output buffer, and SCI_EVT is set while one is left.
struct Honest {
    queue: VecDeque<u8>,
    out: Option<u8>,
    now: u64,
}

impl EventIo for Honest {
    fn read(&mut self, port: u16, _: u8) -> Option<u16> {
        if port == PORTS.data {
            return Some(u16::from(self.out.take().unwrap_or(0)));
        }
        let sci = if self.queue.is_empty() { 0 } else { SCI_EVT };
        Some(sci | if self.out.is_some() { OBF } else { 0 })
    }
    fn write(&mut self, port: u16, _: u8, v: u16) -> bool {
        if port == PORTS.command && v == QR_EC {
            self.out = Some(self.queue.pop_front().unwrap_or(0));
        }
        true
    }
    fn sleep(&mut self, ms: u64) {
        self.now += ms;
    }
    fn now_ms(&mut self) -> u64 {
        self.now
    }
}

/// An EC whose every byte is the input's.
struct Hostile<'a> {
    bytes: &'a [u8],
    at: usize,
    slept: u64,
}

impl Hostile<'_> {
    fn next(&mut self) -> u8 {
        let b = self.bytes.get(self.at % self.bytes.len().max(1)).copied().unwrap_or(0);
        self.at += 1;
        b
    }
}

impl EventIo for Hostile<'_> {
    fn read(&mut self, _: u16, _: u8) -> Option<u16> {
        let b = self.next();
        (b != 0xEE).then_some(u16::from(b))
    }
    fn write(&mut self, _: u16, _: u8, _: u16) -> bool {
        self.next() != 0xEE
    }
    fn sleep(&mut self, ms: u64) {
        self.slept += ms;
    }
}

fn honest(data: &[u8]) {
    let (&n, rest) = data.split_first().unwrap_or((&0, &[]));
    let n = usize::from(n) + usize::from(rest.first().copied().unwrap_or(0) & 0x3F);
    let events: Vec<u8> = (0..n).map(|i| rest.get(i + 1).copied().unwrap_or(1).max(1)).collect();
    let steps = rest.get(n + 1..).unwrap_or(&[]);
    let mut ec = Honest { queue: events.iter().copied().collect(), out: None, now: 0 };
    let (mut storms, mut got, mut flooded) = (Storms::default(), Vec::new(), false);
    for pass in 0..64 {
        let d = drain(&PORTS, &mut ec, &mut storms).expect("an honest EC always answers");
        assert!(d.queries.len() <= MAX_QUERIES, "{} in one pass", d.queries.len());
        let left = !ec.queue.is_empty();
        assert_eq!(d.more, d.queries.len() == MAX_QUERIES && !d.flooded && left, "pass {pass}");
        assert!(!(d.more && d.flooded), "more past a flood");
        got.extend(d.queries);
        assert_eq!(got[..], events[..got.len()], "in order, none dropped, none twice");
        if d.flooded {
            flooded = true;
            break;
        }
        if !d.more {
            break;
        }
        ec.now += u64::from(steps.get(pass).copied().unwrap_or(0)) * 10;
    }
    assert!(flooded || got.len() == events.len(), "{} of {} events", got.len(), events.len());
}

fn hostile(data: &[u8]) {
    let mut ec = Hostile { bytes: data, at: 0, slept: 0 };
    let mut storms = Storms::default();
    for _ in 0..4 {
        let before = ec.slept;
        let Ok(d) = drain(&PORTS, &mut ec, &mut storms) else { continue };
        assert!(d.queries.len() <= MAX_QUERIES && d.queries.iter().all(|q| *q != 0));
        assert!(!d.more || (d.queries.len() == MAX_QUERIES && !d.flooded), "{d:?}");
        let bound = (MAX_QUERIES as u64 + 1) * u64::from(TRANSACTION_MS);
        assert!(ec.slept - before <= bound, "a pass slept {} ms", ec.slept - before);
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else { return };
    match mode & 1 {
        0 => honest(rest),
        _ => hostile(rest),
    }
});
