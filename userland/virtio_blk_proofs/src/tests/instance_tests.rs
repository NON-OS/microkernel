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

//! One capsule per virtio-blk function: the index argv names, the name and
//! reply endpoint each index serves under, the function each takes, and the
//! GET_ID request the serial is read with.

use nonos_libc::{present, Bar, DeviceRecord, BAR_KIND_MMIO, BUS_KIND_PCI};

use super::model::{Rig, DATA_PHYS, IRQ};
use super::script::answer_each;
use crate::constants::{ID_BYTES, VIRTIO_BLK_T_GET_ID};
use crate::discover::find_virtio_blk;
use crate::io::submit;
use crate::protocol::instance::{name_of, parse, reply_of, MAX};
use crate::queue::Direction;

#[test]
fn instances_zero_one_and_two_have_their_own_names_and_reply_endpoints() {
    assert_eq!(name_of(0), Some("driver.virtio_blk0"));
    assert_eq!(name_of(1), Some("driver.virtio_blk1"));
    assert_eq!(name_of(2), Some("driver.virtio_blk2"));
    assert_eq!(reply_of(0), Some(0x1_0000_0008), "the first keeps slot 8");
    assert_eq!(reply_of(1), Some(4_294_967_544));
    assert_eq!(reply_of(2), Some(4_294_967_545));
    assert_eq!((name_of(MAX), reply_of(MAX)), (None, None), "none past the manifest");
}

#[test]
fn the_index_is_read_from_argv_and_a_bad_one_is_no_instance() {
    assert_eq!(parse(b""), Some(0), "no argument: the first instance");
    assert_eq!(parse(b"--other\0"), Some(0));
    assert_eq!(parse(b"--nonos-blk-instance=1\0"), Some(1));
    assert_eq!(parse(b"x\0--nonos-blk-instance=2"), Some(2));
    for bad in
        [&b"--nonos-blk-instance=4"[..], b"--nonos-blk-instance=", b"--nonos-blk-instance=+1"]
    {
        assert_eq!(parse(bad), None, "{}", String::from_utf8_lossy(bad));
    }
}

fn record(id: u64, device: u16) -> DeviceRecord {
    let mut r = DeviceRecord::empty();
    (r.device_id, r.vendor, r.device, r.bus_kind) = (id, 0x1AF4, device, BUS_KIND_PCI);
    r.bars[1] = Bar { kind: BAR_KIND_MMIO, size: 0x1000, ..r.bars[1] };
    r
}

#[test]
fn instance_n_takes_the_nth_function_in_the_brokers_order() {
    let nic = record(5, 0x1000);
    present(&[record(7, 0x1042), nic, record(3, 0x1001), record(9, 0x1042)]);
    let ids: Vec<Option<u64>> = (0..4).map(|n| find_virtio_blk(n).map(|f| f.device_id)).collect();
    assert_eq!(ids, [Some(7), Some(3), Some(9), None], "the NIC is never counted");
}

#[test]
fn get_id_reads_twenty_bytes_into_the_data_buffer() {
    let rig = Rig::modern();
    let mut q = rig.queue();
    answer_each(&rig, ID_BYTES + 1);
    assert_eq!(submit(rig.transport(), &mut q, IRQ, Direction::Id, 0, 0), Ok(()));
    assert_eq!(rig.header.wrote32(0), VIRTIO_BLK_T_GET_ID);
    let at = 16;
    let addr = u64::from(rig.ring.wrote32(at)) | u64::from(rig.ring.wrote32(at + 4)) << 32;
    assert_eq!((addr, rig.ring.wrote32(at + 8)), (DATA_PHYS, ID_BYTES));
    assert_eq!(rig.ring.wrote16(at + 12), 1 | 2, "device-writable, chained to the status");
}
