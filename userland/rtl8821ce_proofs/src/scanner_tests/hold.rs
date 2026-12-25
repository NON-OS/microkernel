// NONOS Operating System (AGPL-3.0-or-later)
//! How long one pass of the scan holds the core. The ring is filled with
//! beacons of different networks, as on a busy channel, and the scanner
//! drains it a pass at a time, each pass as the serve loop runs it between
//! two receives. On one core a key pressed during a scan waits at least that
//! long; the line it prints is what tools/kvm-host/radio-hold.sh reads.

use std::time::Instant;

use super::super::state::Scanner;
use super::rig::{Dma, STA};
use crate::link::RtlLink;
use crate::rx::ring::RX_DESC_COUNT;
use crate::tests_all::linkport_tests::card::Card;
use crate::tests_all::linkport_tests::rxbuf::RxBuf;

/// Rings filled and drained.
const ROUNDS: usize = 400;

/// A beacon of network `n`, as the chip hands it up, its FCS still on.
fn beacon(n: u8) -> Vec<u8> {
    let bssid = [0x02, 0xB0, 0, 0, 0, n];
    let mut f = vec![0x80, 0, 0, 0];
    [[0xFF; 6], bssid, bssid].iter().for_each(|a| f.extend_from_slice(a));
    f.extend_from_slice(&[0x10, 0x00]);
    f.extend_from_slice(&[0u8; 8]);
    f.extend_from_slice(&[0x64, 0, 0x01, 0x04]);
    let name = format!("network-{n:03}");
    f.extend_from_slice(&[0, name.len() as u8]);
    f.extend_from_slice(name.as_bytes());
    f.extend_from_slice(&[3, 1, 6, 0xFC, 0xFC, 0xFC, 0xFC]);
    f
}

#[test]
fn hold_a_drain_pass_of_a_full_ring() {
    let frames: Vec<_> = (0..RX_DESC_COUNT - 1).map(|n| beacon(n as u8)).collect();
    let mut held = Vec::new();
    let mut heard = 0u32;
    for _ in 0..ROUNDS {
        let mut rx = RxBuf::new(0x4000_0000);
        frames.iter().enumerate().for_each(|(i, f)| rx.stage(i as u32, f));
        let card = Card::new(0, frames.len() as u32);
        let (ring, bufs, rx_ring) =
            (Dma::new(1 << 12, 0x1000), Dma::new(1 << 16, 0x2000), Dma::new(1 << 12, 0x3000));
        let mut link = RtlLink::new(card.clone(), ring, bufs, rx_ring, rx, STA);
        let mut s = Scanner::new();
        loop {
            let before = s.raw;
            let t = Instant::now();
            s.drain(&mut link, &card);
            held.push(t.elapsed().as_nanos() as u64);
            if s.raw == before {
                break;
            }
        }
        heard = s.beacons;
    }
    assert_eq!(heard, frames.len() as u32, "every beacon of the ring was heard");
    held.sort_unstable();
    let at = |q: usize| held[(held.len() * q / 100).min(held.len() - 1)] / 1000;
    println!(
        "[HOLD] rtl8821ce scan drain pass over {} passes: p50 {} us, p99 {} us, max {} us",
        held.len(),
        at(50),
        at(99),
        held[held.len() - 1] / 1000
    );
}

/// Tunes counted per channel of the scan.
const TUNES: usize = 200;

#[test]
fn hold_a_channel_hop() {
    use super::super::channels::SCAN_CHANNELS;
    use crate::phy::channel::{set_rf, Bw};
    let card = Card::new(0, 0);
    let mut held = Vec::new();
    for _ in 0..TUNES {
        for &ch in SCAN_CHANNELS.iter() {
            let t = Instant::now();
            set_rf(&card, ch, Bw::W20);
            held.push(t.elapsed().as_nanos() as u64);
        }
    }
    let writes = card.writes.borrow().len() / held.len();
    held.sort_unstable();
    let at = |q: usize| held[(held.len() * q / 100).min(held.len() - 1)] / 1000;
    // The register writes cost what the bus takes on the machine; here they
    // are memory, so this is the spin of the driver between them.
    println!(
        "[HOLD] rtl8821ce scan channel hop over {} hops, {writes} register writes each: \
         p50 {} us, p99 {} us, max {} us",
        held.len(),
        at(50),
        at(99),
        held[held.len() - 1] / 1000
    );
}

/// The receive and the turn of serve/run.rs, its receive failing at once as
/// on an inbox that is gone: how many turns the loop takes in a second of the
/// clock, a scan pass each. A loop that sleeps on such a receive takes about
/// ten; one that does not would hold the core the whole second.
#[test]
fn hold_a_turn_whose_receive_fails_at_once() {
    let mut rx = [0u8; 64];
    let start = nonos_libc::mk_uptime_ms();
    let mut turns = 0u32;
    while nonos_libc::mk_uptime_ms() - start < 1_000 {
        let mut sender = 0u32;
        let n = nonos_libc::ipc_recv_from(0, &mut rx, 100, &mut sender, None);
        assert!(!nonos_libc::recv_ready(n), "a failed receive is never served");
        turns += 1;
    }
    println!("[TURN] rtl8821ce serve loop, its receive failing at once: {turns} turns a second");
    assert!(turns <= 11, "the loop sleeps between turns: {turns} a second");
}
