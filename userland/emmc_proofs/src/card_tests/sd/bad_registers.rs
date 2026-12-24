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

//! An SD card whose CID holds no printable name, or whose CSD names the
//! largest size its version allows, is still brought up and served: its
//! name is the `?`-marked product name IDENTIFY can send, and its size
//! fits the 32-bit address the read and write commands carry.

use crate::model::sd::{sdsc, SdCfg};
use crate::model::{sd_slot, Rig};
use crate::protocol::{encode_identify, MEDIUM_SD};

fn named(name: [u8; 5], psn: u32) -> (Vec<u8>, Vec<u8>) {
    let rig = Rig::sd(sd_slot(), SdCfg { name, psn, ..SdCfg::default() });
    let disk = rig.disk(false).expect("a bad name refuses no card");
    let n = disk.names();
    assert!(encode_identify(n.model(), &n.serial, MEDIUM_SD).is_some(), "IDENTIFY sends it");
    rig.assert_clean();
    (n.model().to_vec(), n.serial.to_vec())
}

#[test]
fn a_cid_of_unprintable_bytes_is_named_with_marks_identify_sends() {
    assert_eq!(
        named([0x00, 0xff, 0x1b, b'A', 0x7f], 0),
        (b"SD ???A?".to_vec(), b"00000000".to_vec())
    );
    assert_eq!(named([0; 5], u32::MAX), (b"SD".to_vec(), b"FFFFFFFF".to_vec()));
    assert_eq!(named(*b"AB   ", 0x0a0b_0c0d).0, b"SD AB");
}

#[test]
fn the_largest_csd_of_each_version_fits_the_32_bit_address() {
    let rig = Rig::sd(sd_slot(), SdCfg { c_size: 0x3f_ffff, ..SdCfg::default() });
    let c = rig.disk(false).expect("a 2 TiB card").card;
    assert_eq!(c.sectors, 1 << 32, "every sector reached by a 32-bit sector address");
    let big = SdCfg { c_size: 0xfff, c_size_mult: 7, read_bl_len: 11, ..sdsc() };
    let rig = Rig::sd(sd_slot(), big);
    let c = rig.disk(false).expect("a 4 GiB byte-addressed card").card;
    assert_eq!(c.sectors * 512, 1 << 32, "every byte reached by a 32-bit byte address");
}
