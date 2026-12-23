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
//! dword inside the ring.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rtl8139_proofs::constants::dma::{RX_BUF_BYTES, RX_BUF_DATA_BYTES};
use rtl8139_proofs::constants::regs::RX_STATUS_OK;
use rtl8139_proofs::constants::MAX_ETHERNET_FRAME;
use rtl8139_proofs::part::{driver_over, part};
use rtl8139_proofs::rx::recv_one;

fn u16_at(ring: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ring[at], ring[at + 1]])
}

fuzz_target!(|data: &[u8]| {
    let Some((k, fill)) = data.split_first_chunk::<4>() else { return };
    let _part = part(false);
    let start = usize::from(u16::from_le_bytes([k[0], k[1]])) * 4 % RX_BUF_DATA_BYTES;
    let mut ring = vec![0u8; RX_BUF_BYTES].into_boxed_slice();
    let n = fill.len().min(RX_BUF_BYTES - start);
    ring[start..start + n].copy_from_slice(&fill[..n]);
    let mut d = driver_over(ring.as_ptr() as u64);
    d.rx_offset = start;
    let room = 64 + usize::from(k[2]) * 8;
    let mut out = vec![0u8; room];
    for _ in 0..1 + k[3] % 16 {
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
