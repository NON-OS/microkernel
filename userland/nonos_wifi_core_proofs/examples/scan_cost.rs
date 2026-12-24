// NONOS Operating System (AGPL-3.0-or-later)
//! cargo run --release --example scan_cost -- [RUNS]
//!
//! The host time of the Wi-Fi background scan's own work, the part that
//! does not wait on the air: each beacon read for its name and security,
//! one whole sweep of the world domain's channels with a radio that hands
//! the scanner the same beacons on each, and the list encoded for the
//! Settings panel. The air is a fixed set of 48 networks, more than the
//! list holds, so the sweep also replaces old ones. Each step is timed RUNS
//! times (21 if not given) and the fastest printed, in nanoseconds, one
//! tab-separated row per step with the count of what it found, so two
//! commits can be seen doing the same work. scan_cost.py runs it at two
//! commits and compares.

use std::cell::Cell;
use std::process::ExitCode;
use std::time::Instant;

use nonos_wifi_core::dot11::parse::parse_beacon;
use nonos_wifi_core::regdom::{Band, ScanPlan, PASSIVE_DWELL_MS, WORLD};
use nonos_wifi_core::scan_list::{beacon_flags, ScanResults};
use nonos_wifi_core::softmac::scanner::Scanner;
use nonos_wifi_core::softmac::{Env, Radio, RxInfo};

const NETWORKS: usize = 48;
const STEPS: [&str; 3] = ["beacons", "sweep", "encode"];

/// A beacon from `bssid` named `ssid` on `channel`, WPA2 (PSK) or WPA3 (SAE).
fn beacon(bssid: [u8; 6], ssid: &[u8], channel: u8, sae: bool) -> Vec<u8> {
    let mut f = vec![0x80, 0x00, 0, 0];
    f.extend_from_slice(&[0xff; 6]);
    f.extend_from_slice(&bssid);
    f.extend_from_slice(&bssid);
    f.extend_from_slice(&[0, 0]);
    f.extend_from_slice(&[0; 8]);
    f.extend_from_slice(&100u16.to_le_bytes());
    f.extend_from_slice(&0x0011u16.to_le_bytes());
    f.push(0);
    f.push(ssid.len() as u8);
    f.extend_from_slice(ssid);
    f.extend_from_slice(&[3, 1, channel]);
    let akm = if sae { 8 } else { 2 };
    f.extend_from_slice(&[48, 20, 1, 0, 0x00, 0x0f, 0xac, 4, 1, 0, 0x00, 0x0f, 0xac, 4]);
    f.extend_from_slice(&[1, 0, 0x00, 0x0f, 0xac, akm, 0x00, 0x00]);
    f
}

/// The air: every network, with the band and channel it is on.
fn air() -> Vec<(Band, u8, Vec<u8>)> {
    let channels: [(Band, u8); 8] = [
        (Band::Ghz2, 1),
        (Band::Ghz2, 6),
        (Band::Ghz2, 11),
        (Band::Ghz5, 36),
        (Band::Ghz5, 44),
        (Band::Ghz5, 100),
        (Band::Ghz5, 149),
        (Band::Ghz5, 157),
    ];
    (0..NETWORKS)
        .map(|i| {
            let (band, ch) = channels[i % channels.len()];
            let bssid = [0x02, 0, 0, 0, 0, i as u8];
            let ssid = format!("network-{i:02}");
            (band, ch, beacon(bssid, ssid.as_bytes(), ch, i % 3 == 0))
        })
        .collect()
}

/// A radio that, tuned to a channel, delivers the beacons on it once.
struct Air<'a> {
    air: &'a [(Band, u8, Vec<u8>)],
    queue: Vec<usize>,
}

impl Radio for Air<'_> {
    fn mac(&self) -> [u8; 6] {
        [0x02, 0, 0, 0, 0xaa, 0xbb]
    }
    fn set_mac(&mut self, _mac: [u8; 6]) -> bool {
        true
    }
    fn bands(&self) -> (bool, bool) {
        (true, true)
    }
    fn tune(&mut self, band: Band, channel: u8) -> bool {
        self.queue = (0..self.air.len())
            .rev()
            .filter(|&i| self.air[i].0 == band && self.air[i].1 == channel)
            .collect();
        true
    }
    fn send(&mut self, _mpdu: &[u8]) -> bool {
        false
    }
    fn recv(&mut self, out: &mut [u8]) -> Option<RxInfo> {
        let f = &self.air[self.queue.pop()?].2;
        out[..f.len()].copy_from_slice(f);
        Some(RxInfo { len: f.len(), rssi_dbm: -60, decrypted: false })
    }
    fn set_bss(&mut self, _bssid: Option<[u8; 6]>) {}
}

/// A clock the sweep moves on by one dwell each step.
struct Clock(Cell<u64>);

impl Env for Clock {
    fn now_ms(&self) -> u64 {
        self.0.get()
    }
    fn random(&mut self, out: &mut [u8]) -> bool {
        out.fill(7);
        true
    }
}

/// One of each step: its nanoseconds and its count.
fn scan(air: &[(Band, u8, Vec<u8>)], sweep_steps: usize) -> [(u128, usize); 3] {
    let mut out = [(0, 0); 3];
    let t = Instant::now();
    for (_, _, f) in air {
        if let Some(info) = parse_beacon(f) {
            out[0].1 += usize::from(beacon_flags(f, info.capability) != 0);
        }
    }
    out[0].0 = t.elapsed().as_nanos();
    let mut radio = Air { air, queue: Vec::new() };
    let clock = Clock(Cell::new(0));
    let mut scanner = Scanner::new();
    let t = Instant::now();
    for _ in 0..sweep_steps {
        scanner.step(&mut radio, &clock, WORLD);
        clock.0.set(clock.0.get() + u64::from(PASSIVE_DWELL_MS));
    }
    out[1].0 = t.elapsed().as_nanos();
    out[1].1 = scanner.results().count();
    let mut buf = [0u8; 1024];
    let results: &ScanResults = scanner.results();
    let t = Instant::now();
    out[2].1 = results.encode(&mut buf);
    out[2].0 = t.elapsed().as_nanos();
    out
}

fn main() -> ExitCode {
    let runs: usize = std::env::args().nth(1).and_then(|r| r.parse().ok()).unwrap_or(21);
    let air = air();
    // One whole sweep, then the first step of the next, which ends it.
    let sweep_steps = ScanPlan::new(WORLD, true, true).count() + 2;
    let mut best = [(u128::MAX, 0); 3];
    for _ in 0..runs.max(1) {
        for (b, r) in best.iter_mut().zip(scan(&air, sweep_steps)) {
            *b = (b.0.min(r.0), r.1);
        }
    }
    println!("step\tns\tcount");
    for (name, (ns, count)) in STEPS.iter().zip(best) {
        println!("{name}\t{ns}\t{count}");
    }
    ExitCode::SUCCESS
}
