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

//! A scan and a join fit a heap far under the driver's own cap, whatever
//! the air sends. This binary's allocator refuses any block that would take
//! the scan and join's live heap past `CAP` (a refusal ends the test run),
//! and keeps the most that was live. A flood of the longest beacons, each
//! one a network the join could take, then a WPA3 join to its SAE commit,
//! stay under it: a small machine's heap is not what stops Wi-Fi.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use nonos_wifi_core::bss::{Candidates, FRAME_MAX, MAX_CANDIDATES};
use nonos_wifi_core::dot11::header::{frame_control, write_header, MAC_HEADER_LEN, TYPE_MGMT};
use nonos_wifi_core::mlme::{Entropy, JoinRequest, Mlme, SAE_ENTROPY};
use nonos_wifi_core::rsn::JoinPolicy;
use nonos_wifi_core::scan_list::{ScanResults, FLAG_WPA3, MAX_RESULTS};

/// The most the scan and join may hold at once: 1/256 of the 16 MiB the
/// Wi-Fi driver's heap may grow to (`libc/src/heap/init.rs`).
const CAP: usize = 64 << 10;

static ARMED: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Capped;

// SAFETY: every block comes from and goes back to the system allocator
// unchanged; the counts only decide whether to ask for it.
unsafe impl GlobalAlloc for Capped {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ARMED.load(Ordering::Relaxed) {
            let live = LIVE.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            if live > CAP {
                LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
                return core::ptr::null_mut();
            }
            PEAK.fetch_max(live, Ordering::Relaxed);
        }
        // SAFETY: the caller's contract for `alloc`, passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ARMED.load(Ordering::Relaxed) {
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        }
        // SAFETY: the caller's contract for `dealloc`, passed on.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Capped = Capped;

const SSID: &[u8] = b"home";
const STA: [u8; 6] = [0x02, 0, 0, 0, 0, 0x02];

/// A WPA3-SAE RSNE.
fn sae() -> Vec<u8> {
    let b =
        [1, 0, 0x00, 0x0f, 0xac, 4, 1, 0, 0x00, 0x0f, 0xac, 4, 1, 0, 0x00, 0x0f, 0xac, 8, 0x80, 0];
    let mut e = vec![48, b.len() as u8];
    e.extend_from_slice(&b);
    e
}

/// A beacon for `SSID` from `bssid` with a SAE RSNE, padded with a vendor
/// element to `len` octets.
fn beacon(bssid: [u8; 6], len: usize) -> Vec<u8> {
    let mut f = vec![0u8; MAC_HEADER_LEN];
    write_header(&mut f, frame_control(TYPE_MGMT, 8), [0xFF; 6], bssid, bssid, 0).unwrap();
    f.extend_from_slice(&[0u8; 8]);
    f.extend_from_slice(&[0x64, 0, 0x11, 0x04]);
    f.extend_from_slice(&[0, SSID.len() as u8]);
    f.extend_from_slice(SSID);
    f.extend_from_slice(&[3, 1, 6]);
    f.extend_from_slice(&sae());
    while f.len() + 2 < len {
        let n = (len - f.len() - 2).min(255);
        f.extend_from_slice(&[221, n as u8]);
        f.resize(f.len() + n, 0xDD);
    }
    f
}

fn bssid(n: u16) -> [u8; 6] {
    let [hi, lo] = n.to_be_bytes();
    [0x02, 0, 0, 0x10, hi, lo]
}

fn entropy() -> Entropy {
    let mut sae = [0u8; SAE_ENTROPY];
    for (i, b) in sae.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(37).wrapping_add(11);
    }
    Entropy { snonce: [0x52; 32], sae, rekey: [0x6B; 32] }
}

#[test]
fn a_flooded_scan_and_a_join_fit_a_small_heap() {
    let frames: Vec<Vec<u8>> =
        (0..64 * MAX_CANDIDATES as u16).map(|n| beacon(bssid(n), FRAME_MAX)).collect();
    assert!(frames.iter().all(|f| f.len() == FRAME_MAX), "the longest frames kept");
    PEAK.store(0, Ordering::Relaxed);
    ARMED.store(true, Ordering::Relaxed);

    let mut scan = ScanResults::new();
    for (n, _) in frames.iter().enumerate() {
        scan.heard(bssid(n as u16), SSID, FLAG_WPA3, (n % 100) as u8);
    }
    scan.end_sweep();
    let listed = scan.count();

    let mut found = Candidates::new(SSID, JoinPolicy::ANY);
    for (n, f) in frames.iter().enumerate() {
        found.hear(f, 6, (n % 100) as u8);
    }
    let candidate = found.found();

    let mut m = Mlme::join(&JoinRequest {
        our_mac: STA,
        ssid: SSID,
        passphrase: b"correct horse",
        policy: JoinPolicy::ANY,
        entropy: entropy(),
    });
    let commit = m.on_mgmt(&frames[0]).tx;
    drop((m, found, scan));

    ARMED.store(false, Ordering::Relaxed);
    let peak = PEAK.load(Ordering::Relaxed);
    assert_eq!(listed, MAX_RESULTS, "the scan keeps its bound");
    assert!(candidate, "the flood gave candidates");
    assert!(commit.is_some(), "the join sent its SAE commit");
    assert!(peak <= CAP, "peak {peak} B");
    assert!(peak > 0, "the allocator saw the work");
}
