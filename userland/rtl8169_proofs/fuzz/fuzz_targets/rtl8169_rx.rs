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

//! Descriptors the part wrote, one after another round the ring, with the
//! interrupt status it raised, read by the recv_one of the driver: never a
//! panic, nothing copied but one whole frame inside its slot within the
//! Ethernet bound and the buffer of the caller, every slot read handed back to
//! the part, and a slot the part still owns or an interrupt error leaves
//! the ring where it was.

#![no_main]

use std::cell::RefCell;

use libfuzzer_sys::fuzz_target;
use nonos_devmodel::FakeBar;
use rtl8169_proofs::chip::Chip;
use rtl8169_proofs::constants::queue::{BUFFER_SIZE, RX_DESC_COUNT};
use rtl8169_proofs::constants::regs::{DESC_EOR, DESC_FS, DESC_LEN_MASK, DESC_LS, DESC_OWN};
use rtl8169_proofs::constants::regs::{DESC_RX_RES, ISR_RER};
use rtl8169_proofs::constants::MAX_ETHERNET_FRAME;
use rtl8169_proofs::memory::{Memory, CHIP, RX_BUF_DA};
use rtl8169_proofs::queue::desc::{desc, desc_mut, Descriptor};
use rtl8169_proofs::regmap::events_of;
use rtl8169_proofs::rx::recv_one;

const RTL8125B: Chip = Chip::new(63, "RTL8125B", 0x641);
const UNTOUCHED: u8 = 0xA5;

thread_local! {
    /// One window and one set of rings for every input: the driver only
    /// reads the buffers, and each descriptor it reads is written first.
    static PART: (FakeBar, RefCell<Memory>, Vec<u8>) = {
        let mut mem = Memory::new();
        for (i, b) in mem.rx_buf.iter_mut().enumerate() {
            *b = (i * 7 + i / BUFFER_SIZE) as u8;
        }
        let slots = mem.rx_buf.clone();
        (FakeBar::new(0x100), RefCell::new(mem), slots)
    };
}

/// What the driver must make of `opts1`: the length of the frame without its
/// CRC, or `None` for a descriptor that is not one whole frame that fits.
fn frame_of(opts1: u32, room: usize) -> Option<usize> {
    let len = (opts1 & DESC_LEN_MASK) as usize;
    let whole = opts1 & (DESC_FS | DESC_LS) == DESC_FS | DESC_LS;
    let fits = len > 4 && len <= BUFFER_SIZE && len - 4 <= MAX_ETHERNET_FRAME && len - 4 <= room;
    (whole && opts1 & DESC_RX_RES == 0 && fits).then(|| len - 4)
}

fuzz_target!(|data: &[u8]| PART.with(|(bar, mem, slots)| run(data, bar, mem, slots)));

fn run(data: &[u8], bar: &FakeBar, mem: &RefCell<Memory>, slots: &[u8]) {
    let Some((&[pick, lo, hi], steps)) = data.split_first_chunk::<3>() else { return };
    let chip = if pick & 1 == 0 { CHIP } else { RTL8125B };
    let room = u16::from_le_bytes([lo, hi]) as usize % (BUFFER_SIZE + 64);
    let mut d = mem.borrow_mut().driver_with(bar, chip);
    let ev = events_of(chip.ver);
    for step in steps.chunks_exact(5).take(4 * RX_DESC_COUNT) {
        let opts1 = u32::from_le_bytes([step[0], step[1], step[2], step[3]]);
        let rer = step[4] & 1 != 0;
        let isr = if rer { ISR_RER } else { 0 };
        if ev.wide {
            bar.present32(ev.isr, isr as u32);
        } else {
            bar.present16(ev.isr, isr);
        }
        let idx = d.rx.cur;
        let written = Descriptor { opts1, opts2: 0, addr_lo: 0, addr_hi: 0 };
        // SAFETY: `cur` stays below RX_DESC_COUNT and `desc_va` is the
        // start of `mem.rx_desc`, RX_DESC_COUNT descriptors long and kept
        // for the life of the thread; no part runs, so the store races nothing.
        unsafe { desc_mut(d.rx.desc_va, idx, written) };
        let mut out = vec![UNTOUCHED; room];
        let got = recv_one(&mut d, &mut out);
        // SAFETY: as for the store above; `idx` is below RX_DESC_COUNT.
        let after = unsafe { desc(d.rx.desc_va, idx) };
        if rer || opts1 & DESC_OWN != 0 {
            assert!(if rer { got.is_err() } else { got == Ok(None) });
            assert_eq!(d.rx.cur, idx, "the ring moved without a frame");
            assert_eq!(after.opts1, opts1, "a slot not read was handed back");
            assert!(out.iter().all(|&b| b == UNTOUCHED));
            continue;
        }
        let want = frame_of(opts1, room);
        match got {
            Ok(Some(n)) => {
                assert_eq!(Some(n), want);
                assert!(n <= MAX_ETHERNET_FRAME && n <= room);
                let slot = &slots[idx * BUFFER_SIZE..][..n];
                assert_eq!(&out[..n], slot, "bytes not the slot's own");
                assert!(out[n..].iter().all(|&b| b == UNTOUCHED));
            }
            Ok(None) => panic!("a slot the driver owns was passed over"),
            Err(_) => {
                assert_eq!(want, None, "a whole frame that fits was dropped");
                assert!(out.iter().all(|&b| b == UNTOUCHED), "a dropped frame was copied");
            }
        }
        assert_eq!(d.rx.cur, (idx + 1) % RX_DESC_COUNT, "the ring did not move past the slot");
        let eor = if idx == RX_DESC_COUNT - 1 { DESC_EOR } else { 0 };
        assert_eq!(after.opts1, DESC_OWN | eor | BUFFER_SIZE as u32, "slot not handed back");
        let addr = (after.addr_hi as u64) << 32 | after.addr_lo as u64;
        assert_eq!(addr, RX_BUF_DA + (idx * BUFFER_SIZE) as u64);
    }
}
