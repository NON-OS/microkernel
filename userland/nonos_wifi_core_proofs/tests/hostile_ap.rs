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

//! A join of "home" in the air of a hostile access point, simulated on the
//! host. Each round the join hears, from the same BSSID as the real
//! network, beacons naming lookalikes of it (a newline, a NUL, a mark of no
//! width, a direction override, a letter cut short), beacons cut short,
//! grown, or with an SSID length past the frame, and management octets of
//! no frame at all; then the real beacon, and authentication answers that
//! are noise. A lookalike never starts a join; only the real name does;
//! the noise is refused; and every join ends by its step's deadline, never
//! waiting past it. A round's heap is all given back when its join is
//! dropped, so a hundred rounds and more grow nothing. As long as
//! `NONOS_HOSTILE_AP_SECS` asks (600 for the ten-minute run), at least
//! `ROUNDS`. Its own binary, for its allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use nonos_wifi_core::dot11::header::{frame_control, write_header, MAC_HEADER_LEN, TYPE_MGMT};
use nonos_wifi_core::mlme::{Entropy, JoinRequest, Mlme, MlmeState, AUTH_MS, SAE_ENTROPY};
use nonos_wifi_core::rsn::JoinPolicy;

struct Counted;
static LIVE: AtomicIsize = AtomicIsize::new(0);

// SAFETY: every block comes from and goes back to the system allocator
// unchanged; the count beside it touches no memory.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Relaxed);
        // SAFETY: the caller's contract for `alloc`, passed on.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Relaxed);
        // SAFETY: p came from System.alloc above with this same layout.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOCATOR: Counted = Counted;

const ROUNDS: u64 = 100;
const SSID: &[u8] = b"home";
const STA: [u8; 6] = [0x02, 0, 0, 0, 0, 0x02];
const AP: [u8; 6] = [0x02, 0, 0, 0x10, 0, 1];
const T0: u64 = 1_000;

/// Names that look like "home" on a screen that shows them raw.
const LOOKALIKES: [&[u8]; 8] = [
    b"home\n",
    b"home\0",
    b"\0home",
    "ho\u{200B}me".as_bytes(),
    "\u{202E}emoh".as_bytes(),
    b"home\xe2\x80",
    b"Home",
    b"home ",
];

/// WPA2-Personal: CCMP both ways, PSK.
const RSNE_WPA2: [u8; 22] =
    [48, 20, 1, 0, 0x00, 0x0f, 0xac, 4, 1, 0, 0x00, 0x0f, 0xac, 4, 1, 0, 0x00, 0x0f, 0xac, 2, 0, 0];

fn beacon(ssid: &[u8]) -> Vec<u8> {
    let mut f = vec![0u8; MAC_HEADER_LEN];
    write_header(&mut f, frame_control(TYPE_MGMT, 8), [0xFF; 6], AP, AP, 0).unwrap();
    f.extend_from_slice(&[0u8; 8]);
    f.extend_from_slice(&[0x64, 0, 0x11, 0x04]);
    f.extend_from_slice(&[0, ssid.len() as u8]);
    f.extend_from_slice(ssid);
    f.extend_from_slice(&[3, 1, 6]);
    f.extend_from_slice(&RSNE_WPA2);
    f
}

fn entropy() -> Entropy {
    let mut sae = [0u8; SAE_ENTROPY];
    for (i, b) in sae.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(37).wrapping_add(11);
    }
    Entropy { snonce: [0x52; 32], sae, rekey: [0x6B; 32] }
}

/// A small fixed generator, so each run feeds the same air.
fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// A beacon naming a lookalike, then maybe cut, grown, or given an SSID
/// length past its end; or octets of no frame.
fn hostile(seed: &mut u64) -> Vec<u8> {
    let mut f = beacon(LOOKALIKES[(next(seed) % LOOKALIKES.len() as u64) as usize]);
    match next(seed) % 5 {
        0 => f.truncate((next(seed) as usize) % (f.len() + 1)),
        1 => (0..(next(seed) % 300)).for_each(|_| f.push(next(seed) as u8)),
        2 => f[MAC_HEADER_LEN + 13] = 0xff,
        3 => f = (0..(next(seed) % 200)).map(|_| next(seed) as u8).collect(),
        _ => {}
    }
    f
}

/// One join in hostile air; whether the real beacon started it.
fn round(seed: &mut u64) -> bool {
    let mut m = Mlme::join(&JoinRequest {
        our_mac: STA,
        ssid: SSID,
        passphrase: b"correct horse",
        policy: JoinPolicy::ANY,
        entropy: entropy(),
    });
    for _ in 0..40 {
        m.on_mgmt(&hostile(seed));
        assert_eq!(m.state(), MlmeState::Scanning, "a lookalike started no join");
    }
    m.on_mgmt(&beacon(SSID));
    let started = m.state() == MlmeState::Authenticating;
    let end = m.deadline(T0).expect("the authentication has a deadline");
    assert_eq!(end, T0 + AUTH_MS);
    let mut t = T0;
    while m.state() == MlmeState::Authenticating && t < end {
        let noise: Vec<u8> = (0..(next(seed) % 120)).map(|_| next(seed) as u8).collect();
        m.on_mgmt(&noise);
        m.expire(t);
        t += 50;
    }
    m.expire(end);
    assert_eq!(m.state(), MlmeState::Failed, "ended by its deadline");
    assert!(m.expired(), "ran out of time rather than waiting on");
    started
}

#[test]
fn a_hostile_access_point_starts_no_join_and_every_join_ends_in_time() {
    let secs = std::env::var("NONOS_HOSTILE_AP_SECS").ok().and_then(|s| s.parse().ok());
    let until = Instant::now() + Duration::from_secs(secs.unwrap_or(0));
    let mut seed = 0x4057_11e5_u64 ^ secs.unwrap_or(0);
    let mut rounds = 0u64;
    round(&mut seed);
    let base = LIVE.load(Relaxed);
    loop {
        assert!(round(&mut seed), "the real network started the join");
        rounds += 1;
        if rounds.is_multiple_of(25) {
            assert_eq!(LIVE.load(Relaxed), base, "after {rounds} rounds the heap is as it was");
        }
        if rounds >= ROUNDS && Instant::now() >= until {
            break;
        }
    }
    assert_eq!(LIVE.load(Relaxed), base, "after {rounds} rounds the heap is as it was");
    if secs.is_some() {
        println!("hostile_ap: {rounds} joins in hostile air, each refused or ended in time");
    }
}
