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

//! An isoch IN stream over the driver's own rings, ISOCH_DEPTH batches
//! deep: a batch that finds room answers with nothing at once, each in a
//! slot of its own; once the ring holds its depth, or another batch would
//! take a place of the ARMED_RESERVE every other endpoint keeps, a batch
//! collects the oldest first and answers with its packets, packed, then
//! takes a slot no batch on the ring holds.

use nonos_libc::dma_host;

use super::events::transfer;
use super::fixture::{Fixture, SLOT, TRB};
use super::isoch_pipe::{trb_at, CC_MISSED, CC_SUCCESS};
use crate::controller::isoch::flight::{ARMED_RESERVE, ISOCH_DEPTH};
use crate::controller::{isoch_endpoint, isoch_in, IsochEndpoint, IsochPipe};
use crate::error::XhciError;
use crate::protocol::{ISOCH_MAX, ISOCH_PACKETS_MAX};
use crate::rings::event::state::ARMED;
use crate::rings::event::IssuedTransfer;

/// Endpoint 3 IN.
const DCI: u8 = 7;
const TD: u32 = 192;
const N: usize = 4;

fn pipe_in(fx: &Fixture) -> IsochPipe {
    let (ring, buf) = IsochPipe::memory(&fx.pool).expect("isoch pipe");
    let ep = IsochEndpoint {
        ring_phys: ring.phys(),
        ..isoch_endpoint(1, false, DCI, 1, (0, 0), TD as u16)
    };
    IsochPipe::with(ring, buf, ep, false)
}

type Answer = Result<(u8, usize, usize), XhciError>;

fn ask(
    fx: &mut Fixture,
    p: &mut IsochPipe,
    lens: &mut [u16; ISOCH_PACKETS_MAX],
    out: &mut [u8],
) -> Answer {
    isoch_in((fx.db(), fx.intr()), &mut fx.ring, p, (SLOT, N), lens, out)
}

/// The TD `i` of the `k`th batch queued, as the ring holds it.
fn td(p: &IsochPipe, k: usize, i: usize) -> u64 {
    p.ring.phys() + ((k * N + i) as u64) * TRB
}

/// Bytes the controller wrote for TD `i` of the batch in slot `slot`.
fn fill(p: &IsochPipe, slot: usize, i: usize, byte: u8) {
    let at = p.buf.phys() + (slot * ISOCH_MAX) as u64 + i as u64 * u64::from(TD);
    let host = dma_host(at).expect("slot memory") as *mut u8;
    // SAFETY: TD bytes inside the slot, of host memory the pool mapped.
    unsafe { core::ptr::write_bytes(host, byte, TD as usize) };
}

#[test]
fn batches_answer_nothing_until_the_ring_holds_its_depth() {
    let mut fx = Fixture::new();
    let mut p = pipe_in(&fx);
    let (mut lens, mut out) = ([0u16; ISOCH_PACKETS_MAX], vec![0u8; ISOCH_MAX]);
    for k in 0..ISOCH_DEPTH {
        assert_eq!(ask(&mut fx, &mut p, &mut lens, &mut out), Ok((CC_SUCCESS, 0, 0)), "batch {k}");
        for i in 0..N {
            let want = p.buf.phys() + (k * ISOCH_MAX) as u64 + i as u64 * u64::from(TD);
            assert_eq!(trb_at(td(&p, k, i)).get_pointer(), want, "batch {k} TD {i}");
        }
    }
    // The oldest comes back: two whole packets, one short, one missed.
    for (i, byte) in [0x11, 0x22, 0x33, 0x44].into_iter().enumerate() {
        fill(&p, 0, i, byte);
    }
    fx.hc.post(transfer(td(&p, 0, 0), CC_SUCCESS, 0, SLOT, DCI));
    fx.hc.post(transfer(td(&p, 0, 1), CC_SUCCESS, 92, SLOT, DCI));
    fx.hc.post(transfer(td(&p, 0, 2), CC_MISSED, 0, SLOT, DCI));
    fx.hc.post(transfer(td(&p, 0, 3), CC_SUCCESS, 0, SLOT, DCI));
    let got = ask(&mut fx, &mut p, &mut lens, &mut out);
    assert_eq!(got, Ok((CC_MISSED, N, 192 + 100 + 192)));
    assert_eq!(&lens[..N], &[192, 100, 0, 192]);
    assert!(out[..192].iter().all(|&b| b == 0x11));
    assert!(out[192..292].iter().all(|&b| b == 0x22));
    assert!(out[292..484].iter().all(|&b| b == 0x44), "the missed packet takes no room");
    assert_eq!(trb_at(td(&p, ISOCH_DEPTH, 0)).get_pointer(), p.buf.phys(), "slot 0 again");
}

/// Arm `taken` places for other endpoints.
fn take(fx: &mut Fixture, taken: usize) {
    for n in 0..taken {
        let (slot, dci) = (100 + (n / 2) as u8, 3 + 2 * (n % 2) as u8);
        assert!(fx.ring.expect(IssuedTransfer { phys: 0x10_0000, slot, dci }));
    }
}

#[test]
fn a_stream_leaves_the_reserve_free_for_every_other_endpoint() {
    let mut fx = Fixture::new();
    let mut p = pipe_in(&fx);
    let (mut lens, mut out) = ([0u16; ISOCH_PACKETS_MAX], vec![0u8; ISOCH_MAX]);
    let fits = (ARMED - ARMED_RESERVE) / N;
    for k in 0..fits.min(ISOCH_DEPTH) {
        assert_eq!(ask(&mut fx, &mut p, &mut lens, &mut out), Ok((CC_SUCCESS, 0, 0)), "batch {k}");
    }
    assert!(fx.ring.can_expect_n(ARMED_RESERVE), "the reserve stays free");
}

#[test]
fn with_few_event_places_the_oldest_is_collected_sooner() {
    let mut fx = Fixture::new();
    let mut p = pipe_in(&fx);
    // Places for two batches' TDs past the reserve.
    for n in 0..ARMED - ARMED_RESERVE - 2 * N {
        let (slot, dci) = (100 + (n / 2) as u8, 3 + 2 * (n % 2) as u8);
        assert!(fx.ring.expect(IssuedTransfer { phys: 0x10_0000, slot, dci }));
    }
    let (mut lens, mut out) = ([0u16; ISOCH_PACKETS_MAX], vec![0u8; ISOCH_MAX]);
    for k in 0..2 {
        assert_eq!(ask(&mut fx, &mut p, &mut lens, &mut out), Ok((CC_SUCCESS, 0, 0)), "batch {k}");
    }
    for i in 0..N {
        fx.hc.post(transfer(td(&p, 0, i), CC_SUCCESS, 0, SLOT, DCI));
    }
    assert_eq!(ask(&mut fx, &mut p, &mut lens, &mut out), Ok((CC_SUCCESS, N, N * 192)));
    let third = p.buf.phys() + 2 * ISOCH_MAX as u64;
    assert_eq!(trb_at(td(&p, 2, 0)).get_pointer(), third, "a slot no batch on the ring holds");
}

#[test]
fn a_stream_with_nothing_queued_takes_places_from_the_reserve() {
    let mut fx = Fixture::new();
    let mut p = pipe_in(&fx);
    take(&mut fx, ARMED - N);
    let (mut lens, mut out) = ([0u16; ISOCH_PACKETS_MAX], vec![0u8; ISOCH_MAX]);
    assert_eq!(ask(&mut fx, &mut p, &mut lens, &mut out), Ok((CC_SUCCESS, 0, 0)));
}

#[test]
fn with_no_place_and_nothing_queued_no_batch_is_queued() {
    let mut fx = Fixture::new();
    let mut p = pipe_in(&fx);
    for n in 0..ARMED - N + 1 {
        let (slot, dci) = (100 + (n / 2) as u8, 3 + 2 * (n % 2) as u8);
        assert!(fx.ring.expect(IssuedTransfer { phys: 0x10_0000, slot, dci }));
    }
    let (mut lens, mut out) = ([0u16; ISOCH_PACKETS_MAX], vec![0u8; ISOCH_MAX]);
    assert_eq!(ask(&mut fx, &mut p, &mut lens, &mut out), Err(XhciError::TooManyArmed));
    assert_eq!(p.ring.enqueue_phys(), p.ring.phys(), "no TD queued");
}
