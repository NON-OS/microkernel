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

//! Any run of frames given to a station on a joined link, as a driver gives
//! it what the radio heard. The input picks for each frame whether it is
//! sealed as the access point would, under the pairwise or the group key.
//! Nothing panics; only a sealed data frame reaches the network stack, whole
//! and under its own addresses, and only with a packet number above the last
//! one taken; a link that was ended takes no further frame.

#![no_main]

use std::collections::BTreeMap;

use libfuzzer_sys::fuzz_target;
use nonos_wifi_core::dot11::ccmp::{self, view};
use nonos_wifi_core::dot11::gcmp;
use nonos_wifi_core::rsn::TemporalKey;
use nonos_wifi_core::station::{Ccmp, LinkStation, Rx, RxDrop};

const US: [u8; 6] = [2, 0, 0, 0, 0, 2];
const AP: [u8; 6] = [2, 0, 0, 0, 0, 1];
const LLC_SNAP: [u8; 6] = [0xaa, 0xaa, 3, 0, 0, 0];
const FRAMES: usize = 16;

fn seal(gcmp: bool, f: &[u8], pn: u64, key: u8) -> Option<Vec<u8>> {
    if gcmp {
        gcmp::encrypt(f, pn, &[key; 32])
    } else {
        ccmp::encrypt(f, pn, &[key; 16])
    }
}

/// The frame as the input gives it, or moved onto this link.
fn shape(ctl: u8, body: &[u8]) -> Vec<u8> {
    let mut f = body.to_vec();
    if ctl & 1 != 0 && f.len() >= 24 {
        if ctl & 16 == 0 {
            f[4..10].copy_from_slice(if ctl & 2 != 0 { &[0xff; 6] } else { &US });
        }
        f[10..16].copy_from_slice(&AP);
        // A management frame names the network in its third address as well.
        if f[0] & 0x0c == 0 {
            f[16..22].copy_from_slice(&AP);
        }
    }
    if ctl & 4 != 0 && f.len() >= 30 {
        // A whole data frame from the access point, QoS left to the input.
        f[0] = 0x08 | f[0] & 0x80;
        f[1] = 0x02;
        f[22] &= 0xf0;
        let at = view(&f).map_or(24, |v| v.hdr_len);
        if f.len() >= at + 6 {
            f[at..at + 6].copy_from_slice(&LLC_SNAP);
        }
    }
    f
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, mut rest)) = data.split_first() else { return };
    let gcmp = mode & 1 != 0;
    let (ccmp, group) = if gcmp {
        (Ccmp::Gcmp256 { tk: [0x42; 32] }, TemporalKey::Gcmp256([0x24; 32]))
    } else {
        (Ccmp::Software { tk: [0x42; 16] }, TemporalKey::Ccmp128([0x24; 16]))
    };
    let mut sta = LinkStation::new(US);
    sta.associate(AP, ccmp);
    assert!(sta.set_group_key(0, group, 0));
    let mut taken = BTreeMap::new();
    let mut ended = false;
    for _ in 0..FRAMES {
        let Some((&[ctl, pn, len], tail)) = rest.split_first_chunk::<3>() else { break };
        let (body, next) = tail.split_at(usize::from(len).min(tail.len()));
        rest = next;
        let plain = shape(ctl, body);
        let to_all = plain.get(4).is_some_and(|a| a & 1 != 0);
        let sealed = (ctl & 8 != 0)
            .then(|| seal(gcmp, &plain, u64::from(pn), if to_all { 0x24 } else { 0x42 }))
            .flatten();
        let rx = sta.receive(sealed.as_ref().unwrap_or(&plain), false);
        if ended {
            assert!(matches!(rx, Rx::Dropped(_)), "a frame taken on a link that ended");
            continue;
        }
        match rx {
            Rx::Ethernet(eth) => {
                assert!(sealed.is_some(), "a frame taken that no key sealed");
                let v = view(&plain).unwrap();
                assert!((eth[..6] == US || to_all) && eth[..6] == plain[4..10]);
                assert_eq!(&eth[6..12], &plain[16..22]);
                assert_eq!(&eth[12..], &plain[v.hdr_len + 6..]);
                let last = taken.insert((to_all, v.tid), pn);
                assert!(last.is_none_or(|l| pn > l) && pn > 0, "a frame taken twice");
            }
            Rx::Handshake { .. } => panic!("a handshake with no supplicant"),
            Rx::Lost(_) => {
                assert!(sta.tx_frame(&[0; 14]).is_none(), "a link that ended still sends");
                ended = true;
            }
            Rx::Dropped(RxDrop::NotAssociated) => panic!("a link that ended unsaid"),
            Rx::Send(_) | Rx::Dropped(_) => {}
        }
    }
});
