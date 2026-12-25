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

//! A bulk IN starts on a zeroed page, waited, on a stream or polled, and an
//! OUT leaves its page as it was. The model controller moves no data, so
//! the page reads as the driver left it.

use super::events::{transfer, CC_SUCCESS};
use super::fixture::{Fixture, BULK_IN_DCI, BULK_OUT_DCI, SLOT};
use crate::controller::{bulk_transfer, poll_bulk_in, stream_transfer, StreamPipe};
use crate::dma::DmaRegion;
use crate::protocol::BULK_MAX;

fn page(r: &DmaRegion) -> Vec<u8> {
    let mut out = vec![0x5a; BULK_MAX];
    assert_eq!(r.copy_to(&mut out), BULK_MAX);
    out
}

#[test]
fn an_in_starts_on_a_zeroed_page_and_an_out_keeps_its_own() {
    let mut fx = Fixture::new();
    let mut pipes = fx.bulk_pipes();
    let full = [0x77u8; BULK_MAX];
    // Waited IN, then waited OUT.
    assert!(pipes.buf.copy_from(&full));
    fx.hc.post(transfer(pipes.in_ring.enqueue_phys(), CC_SUCCESS, 0, SLOT, BULK_IN_DCI));
    assert!(bulk_transfer(fx.db(), fx.intr(), &mut fx.ring, &mut pipes, SLOT, true, 512).is_ok());
    assert_eq!(page(&pipes.buf), vec![0; BULK_MAX], "a waited IN");
    assert!(pipes.buf.copy_from(&full));
    fx.hc.post(transfer(pipes.out_ring.enqueue_phys(), CC_SUCCESS, 0, SLOT, BULK_OUT_DCI));
    assert!(bulk_transfer(fx.db(), fx.intr(), &mut fx.ring, &mut pipes, SLOT, false, 512).is_ok());
    assert_eq!(page(&pipes.buf), full.to_vec(), "an OUT");
    // Polled IN: armed on a zeroed page, whether or not it completes.
    assert!(pipes.poll_buf.copy_from(&full));
    let _ = poll_bulk_in(fx.db(), fx.intr(), &mut fx.ring, &mut pipes, SLOT, 512);
    assert_eq!(page(&pipes.poll_buf), vec![0; BULK_MAX], "a polled IN");
    // IN on a stream.
    pipes.in_streams = Some(StreamPipe::new(&fx.pool, 2).expect("streams"));
    assert!(pipes.buf.copy_from(&full));
    let at = pipes.in_streams.as_ref().unwrap().rings[1].enqueue_phys();
    fx.hc.post(transfer(at, CC_SUCCESS, 0, SLOT, BULK_IN_DCI));
    let got = stream_transfer((fx.db(), fx.intr()), &mut fx.ring, &mut pipes, (SLOT, true, 2), 512);
    assert!(got.is_ok(), "{got:?}");
    assert_eq!(page(&pipes.buf), vec![0; BULK_MAX], "an IN on a stream");
}
