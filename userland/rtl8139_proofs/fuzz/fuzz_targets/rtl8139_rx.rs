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
//! Any bytes as what the part wrote into its receive ring, from any dword
//! read position, through the receive path of the driver as it ships
//! (`rx/`) against the part the proof crate models. A frame is handed up
//! only under a good status and a raw length a real frame carries, its
//! length that less the CRC, no longer than Ethernet or the buffer, and its
//! bytes those after its header; the read position then moves to the next
//! dword past it. A header no frame carries starts receive over at 0, and a
//! good frame too long to take is passed over. The position always stays a
//! dword inside the ring. Before any frame the stack may ask for the link
//! (OP_LINK_STATUS) with the cable in or out: the answer is the media
//! status register's, the console names the card and says the state once
//! for each change and for the first answer, and asking moves nothing of
//! receive.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rtl8139_proofs::constants::dma::{RX_BUF_BYTES, RX_BUF_DATA_BYTES};
use rtl8139_proofs::constants::regs::{MSR_LINK_BAD, REG_MSR, RX_STATUS_OK};
use rtl8139_proofs::constants::MAX_ETHERNET_FRAME;
use rtl8139_proofs::part::{driver_over, part};
use rtl8139_proofs::protocol::{Request, HDR_LEN};
use rtl8139_proofs::rx::recv_one;
use rtl8139_proofs::server::handlers::link_status;
use rtl8139_proofs::setup::Driver;
use rtl8139_proofs::shim::{line_up_requests, replies, take_logged};

fn u16_at(ring: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ring[at], ring[at + 1]])
}

const UP: &str = "rtl8139: link up\n";
const DOWN: &str = "rtl8139: link down: the cable is out, or nothing answers at its other end\n";

/// The stack asks for the link with the cable `down` or not: the byte
/// answered, checked against the register, and the line said only when the
/// state is not the one `said` last; receive is left where it was.
fn ask_link(d: &mut Driver, down: bool, said: &mut Option<bool>) {
    d.pio.w8(REG_MSR, if down { MSR_LINK_BAD } else { 0 }).expect("the part takes it");
    let off = d.rx_offset;
    line_up_requests(&[]);
    let req = Request { op: 2, flags: 0, request_id: 1, payload_len: 0 };
    let mut tx = [0u8; 64];
    link_status::handle(7, d, &req, &mut tx);
    let reply = replies().pop().expect("a reply").1;
    assert_eq!(reply[HDR_LEN..HDR_LEN + 4], [0; 4], "answered");
    assert_eq!(reply[HDR_LEN + 4], u8::from(!down), "the register's word on the link");
    let lines = take_logged();
    let want = (*said != Some(!down)).then_some(if down { DOWN } else { UP });
    assert_eq!(lines, want.into_iter().map(String::from).collect::<Vec<_>>());
    *said = Some(!down);
    assert_eq!(d.rx_offset, off, "asking for the link moved receive");
}

fuzz_target!(|data: &[u8]| {
    let Some((k, rest)) = data.split_first_chunk::<4>() else { return };
    let Some((link, fill)) = rest.split_first_chunk::<4>() else { return };
    // Which frames the link is asked before, and whether the cable is out.
    let (asks, outs) =
        (u16::from_le_bytes([link[0], link[1]]), u16::from_le_bytes([link[2], link[3]]));
    let mut said = None;
    let _ = take_logged();
    let _part = part(false);
    let start = usize::from(u16::from_le_bytes([k[0], k[1]])) * 4 % RX_BUF_DATA_BYTES;
    let mut ring = vec![0u8; RX_BUF_BYTES].into_boxed_slice();
    let n = fill.len().min(RX_BUF_BYTES - start);
    ring[start..start + n].copy_from_slice(&fill[..n]);
    let mut d = driver_over(ring.as_ptr() as u64);
    d.rx_offset = start;
    let room = 64 + usize::from(k[2]) * 8;
    let mut out = vec![0u8; room];
    for i in 0..1 + k[3] % 16 {
        if asks >> i & 1 != 0 {
            ask_link(&mut d, outs >> i & 1 != 0, &mut said);
        }
        let off = d.rx_offset;
        let (status, raw) = (u16_at(&ring, off), usize::from(u16_at(&ring, off + 2)));
        let next = (off + raw + 4 + 3) / 4 * 4 % RX_BUF_DATA_BYTES;
        let good = status & RX_STATUS_OK != 0 && (8..=1792 + 4).contains(&raw);
        match recv_one(&mut d, &mut out) {
            Ok(Some(n)) => {
                assert!(good && n == raw - 4 && n <= MAX_ETHERNET_FRAME && n <= room);
                assert_eq!(&out[..n], &ring[off + 4..off + 4 + n]);
                assert_eq!(d.rx_offset, next, "the next header after {raw} from {off}");
            }
            Ok(None) => assert_eq!(d.rx_offset, off, "no frame moved the position"),
            Err(_) if good => {
                assert!(raw - 4 > MAX_ETHERNET_FRAME || raw - 4 > room, "a frame refused");
                assert_eq!(d.rx_offset, next, "a frame too long is passed over");
            }
            Err(_) => assert_eq!(d.rx_offset, 0, "a bad header starts receive over"),
        }
        assert!(d.rx_offset % 4 == 0 && d.rx_offset < RX_BUF_DATA_BYTES);
    }
});
