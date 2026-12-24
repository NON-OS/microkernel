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

//! A grant shorter than the controller is given, or at a bus address off
//! its page: the attempt ends on the refused grant, the short grant goes
//! back at once, unused, and the controller is still released.

use crate::constants::CORBLBASE;
use crate::error::HdaError;
use crate::model::CORB_BYTES;
use crate::proofs::fixtures::{alc236_hp, sim_codec};
use crate::proofs::lifecycle::attempt::attempt;
use crate::proofs::lifecycle::board::{board, LOW};

/// EFAULT, what setup/dma.rs answers a grant it gives back unused.
const E_GRANT_SHORT: i64 = -14;

fn with_corb(device_addr: u64, length: u64) {
    let b = board(vec![(0, sim_codec(&alc236_hp()))], &LOW);
    nonos_libc::offer_dma(vec![(b.sim.corb.base(), device_addr, length)]);
    let (r, log) = attempt(&b);
    assert_eq!(r.err(), Some(HdaError::BrokerCallFailed(E_GRANT_SHORT)));
    let unmapped: Vec<u64> = log.iter().filter(|c| c.name == "dma_unmap").map(|c| c.arg).collect();
    assert_eq!(unmapped, [device_addr >> 12], "the short grant given back, and only it: {log:?}");
    assert!(log.iter().any(|c| c.name == "device_release"), "the controller kept: {log:?}");
    assert_eq!(b.sim.bar.wrote32(CORBLBASE as usize), 0, "the CORB address was programmed");
}

#[test]
fn a_corb_granted_short_goes_back_and_the_attempt_ends() {
    with_corb(LOW[0], CORB_BYTES as u64 - 128);
}

#[test]
fn a_corb_off_its_page_goes_back_and_the_attempt_ends() {
    with_corb(LOW[0] + 0x80, CORB_BYTES as u64);
}

#[test]
fn the_grant_is_held_to_the_bytes_and_the_page() {
    let dma = include_str!("../../../../capsule_driver_hda/src/setup/dma.rs");
    assert!(dma.contains("if out.length < bytes || out.device_addr & PAGE_MASK != 0 {"));
    assert!(dma.contains("pub const E_GRANT_SHORT: i64 = -14;"));
}
