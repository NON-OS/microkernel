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

//! Whatever the card writes into the RX buffers and reports as its write
//! index, through `poll_one_info`: no panic; slots taken in ring order up to
//! the index; a frame handed on only from a deliverable descriptor whose
//! frame lies inside its slot and fits the caller's buffer, and it is exactly
//! the slot's bytes at the frame offset; a CRC or ICV drop counted and no
//! other; every slot taken cleared, re-armed and handed back.

#![no_main]

use core::cell::RefCell;

use libfuzzer_sys::fuzz_target;
use rtl8821ce_proofs::fw::dma::DmaMem;
use rtl8821ce_proofs::link::RxBuffers;
use rtl8821ce_proofs::regs::Mmio;
use rtl8821ce_proofs::rx::desc::{parse, rearm};
use rtl8821ce_proofs::rx::poll_one_info;
use rtl8821ce_proofs::rx::regs::REG_RXBD_IDX_MPDUQ;
use rtl8821ce_proofs::rx::ring::{RxState, RX_BUF_STRIDE, RX_DESC_COUNT};
use rtl8821ce_proofs::tx::regs::TRX_BD_HW_IDX_SHIFT;

const N: u32 = RX_DESC_COUNT;
const DEV: u64 = 0xA000_0000;

#[path = "rtl8821ce_rx_model.rs"]
mod rtl8821ce_rx_model;
use rtl8821ce_rx_model::*;

fuzz_target!(|data: &[u8]| {
    let Some((&[wp, start, room], bytes)) = data.split_first_chunk::<3>() else { return };
    let pool = N as usize * RX_BUF_STRIDE;
    let orig: Vec<u8> = match bytes.len() {
        0 => vec![0; pool],
        n => bytes.repeat(pool / n + 1)[..pool].to_vec(),
    };
    let mut buffers = Buffers(orig.clone());
    let ring = Ring(RefCell::new(vec![0u8; N as usize * 8]));
    let card = Card(u32::from(wp) % N);
    let mut state = RxState::new(N);
    state.rp = u32::from(start) % N;
    let mut out = vec![0u8; 64 + usize::from(room) * 8];
    let (mut rp, mut drops) = (state.rp, 0u32);
    while let Some((n, info)) = poll_one_info(&card, &ring, &mut buffers, &mut state, &mut out) {
        let mut want = None;
        while want.is_none() {
            assert_ne!(rp, card.0, "a frame from past the write index");
            let (frame, dropped) = model(&orig, rp, out.len());
            drops += u32::from(dropped);
            want = frame;
            rp = (rp + 1) % N;
        }
        assert_eq!((n, info.pkt_len), (want.as_ref().unwrap().len(), n));
        assert_eq!(Some(&out[..n]), want.as_deref(), "exactly the slot's frame");
    }
    while rp != card.0 {
        drops += u32::from(model(&orig, rp, out.len()).1);
        rp = (rp + 1) % N;
    }
    assert_eq!((state.rp, state.err_drops), (rp, drops));
    let mut slot = u32::from(start) % N;
    while slot != rp {
        let base = RxState::buffer_offset(slot);
        assert!(buffers.0[base..base + RX_BUF_STRIDE].iter().all(|&b| b == 0), "slot left dirty");
        let at = RxState::desc_offset(slot);
        let armed = rearm(DEV + base as u64, RX_BUF_STRIDE);
        assert_eq!(&ring.0.borrow()[at..at + armed.len()], &armed[..], "slot not re-armed");
        slot = (slot + 1) % N;
    }
});
