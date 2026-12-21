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

//! Any bytes as a receive buffer the RTL8852BE fills and as its efuse, through
//! the driver's own source mounted by rtl8852_proofs: a frame taken out is a
//! CRC-clean 802.11 frame that lies inside what the card wrote, copied out
//! whole without its FCS, and the efuse is read only within the log.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rtl8852_proofs::efuse::map;
use rtl8852_proofs::ring::bd::{rx_info, RXBD_INFO_SIZE};
use rtl8852_proofs::rx::desc::{self, TYPE_WIFI};
use rtl8852_proofs::rx::frame::{take, FCS_LEN, MIN_FRAME};

fn frame(buf: &[u8], room: usize) {
    let mut out = vec![0u8; room];
    let Ok((n, _)) = take(buf, &mut out) else { return };
    let info = rx_info(u32::from_le_bytes(buf[..RXBD_INFO_SIZE].try_into().unwrap()));
    assert!(info.fs && info.ls, "a frame split over buffers is never taken");
    let written = (info.len as usize).min(buf.len());
    let d = desc::parse(&buf[..written]).unwrap();
    assert!(d.pkt_type == TYPE_WIFI && !d.crc32_err && !d.icv_err);
    assert!(d.pkt_size >= MIN_FRAME && n == d.pkt_size - FCS_LEN);
    assert!(d.data + d.pkt_size <= written, "the frame lies inside what the card wrote");
    assert_eq!(&out[..n], &buf[d.data..d.data + n]);
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, b)) = data.split_first() else { return };
    if pick & 1 == 0 {
        frame(b, usize::from(pick) * 64);
    } else {
        let last = [map::RFE_TYPE, map::XTAL_K, map::PATH_A_THERM, map::PATH_B_THERM]
            .into_iter()
            .chain(map::RX_GAIN)
            .chain([map::PATH_A_TSSI + 31, map::PATH_B_TSSI + 31])
            .max()
            .unwrap();
        let read = map::parse(b);
        assert_eq!(read.is_some(), b.len() > last, "read exactly when the log holds every field");
        if let Some(e) = read {
            assert_eq!(e.rfe_type, b[map::RFE_TYPE]);
            assert_eq!(e.gain_valid, map::RX_GAIN.iter().any(|&o| b[o] != 0xff));
        }
    }
});
