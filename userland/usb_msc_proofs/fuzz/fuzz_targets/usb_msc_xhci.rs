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
//! Any bytes as what driver.xhci0 answers the mass-storage driver with, read
//! as the driver ships (`xhci/reply.rs`). A reply is taken only when the
//! count received lies inside the buffer and holds a header with the magic,
//! the id asked and a payload of at least its status that fits; its data
//! length is then the payload after the status for a status of 0, any other
//! status is handed up as it came, and anything else is the I/O error. The
//! bytes a transfer moved and the data a reply carries are the count at the
//! data offset, and the data is copied only when that count fits the copy
//! and the reply, and is then exactly those bytes after the prefix.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_msc_proofs::protocol::E_IO;
use usb_msc_proofs::xhci::reply::{data_in, moved, reply};
use usb_msc_proofs::xhci::wire::{DATA_AT, HDR_LEN};

fn word(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
}

fn half(b: &[u8], at: usize) -> Option<usize> {
    b.get(at..at + 2).map(|h| usize::from(u16::from_le_bytes([h[0], h[1]])))
}

fuzz_target!(|data: &[u8]| {
    let Some((k, resp)) = data.split_first_chunk::<8>() else { return };
    let n = i64::from(i16::from_le_bytes([k[0], k[1]]));
    let rid = u32::from(k[2]);
    let (len, head, room) = (usize::from(k[3]) * 4, usize::from(k[4] & 7), usize::from(k[5]));

    let got = usize::try_from(n).ok().and_then(|n| resp.get(..n));
    let framed = got.and_then(|g| {
        let plen = word(g, 16)? as usize;
        let whole = word(g, 0)? == 0x4E58_4843 && word(g, 12)? == rid && plen >= 4;
        (whole && HDR_LEN + plen <= g.len()).then_some((plen, word(g, HDR_LEN)? as i32))
    });
    match (reply(resp, n, rid), framed) {
        (Ok(d), Some((plen, 0))) => assert_eq!(d, plen - 4),
        (Err(s), Some((_, status))) => assert!(status != 0 && s == status),
        (Err(s), None) => assert_eq!(s, E_IO),
        (r, f) => panic!("reply {r:?} for frame {f:?}"),
    }

    let count = half(resp, DATA_AT);
    assert_eq!(moved(resp, len).ok(), count.filter(|_| len >= 4));
    let mut out = vec![0u8; room];
    let from = DATA_AT + head;
    let fits = count.filter(|&c| c <= room && head + c <= len && from + c <= resp.len());
    assert_eq!(data_in(resp, len, head, &mut out).ok(), fits);
    if let Some(c) = fits {
        assert_eq!(&out[..c], &resp[from..from + c]);
    }
});
