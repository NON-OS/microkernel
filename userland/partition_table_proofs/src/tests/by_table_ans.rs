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

//! The SSD of the M5 as the block layer would see it: the same disks read
//! through the driver of its controller (`ans_sectors.rs`) on the model
//! machine, so the table is found in reads of 4096-byte blocks and DMA
//! memory, not in an image. What goes wrong below is never a NONOS disk.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use apple_proofs::apple::ans_regs::AnsModel;
use apple_proofs::apple::ans_sectors::Sectors;
use apple_proofs::apple::ans_start::Ans;
use apple_proofs::apple::sart::Sart;
use apple_proofs::apple::sart_memory::SartMemory;

use super::blocks::disk_of;
use super::build::Part;
use super::by_table::{with_magic, IN_BLOCKS, OTHER};
use crate::ans_model::{Break, Dev, Frames, Machine};
use crate::check;
use crate::hardware::block_device::disk::Disk;
use crate::hardware::block_device::drive::{answer, Answer};
use crate::hardware::block_device::BlockDeviceError as E;

type Ssd = Sectors<Dev<'static>, Dev<'static>, Dev<'static>, Frames<'static>>;

std::thread_local! {
    static SSD: RefCell<Option<Ssd>> = const { RefCell::new(None) };
    static NOW: Cell<u64> = const { Cell::new(0) };
    /// The reads asked for, and the machine that crashes under one of them.
    static READS: Cell<u32> = const { Cell::new(0) };
    static CRASH: Cell<Option<(&'static Machine, u32)>> = const { Cell::new(None) };
}

fn clock() -> u64 {
    NOW.set(NOW.get() + 1);
    NOW.get()
}

fn ssd<T>(f: impl FnOnce(&mut Ssd) -> T) -> T {
    SSD.with_borrow_mut(|s| f(s.as_mut().expect("an SSD")))
}

fn read(_: u32, lba: u64, out: &mut [u8]) -> Result<(), E> {
    if let Some((m, _)) = CRASH.get().filter(|c| c.1 == READS.get()) {
        m.crash();
    }
    READS.set(READS.get() + 1);
    ssd(|s| s.read(lba, out, clock)).map_err(|_| E::DeviceFailure)
}

static ROW: Disk = Disk {
    shown: |_| "the SSD",
    capacity: |_| ssd(|s| s.sectors()).ok_or(E::Dead),
    read,
    write: |_, _, _| panic!("a write to the SSD"),
    fits: |_| true,
    copy_answers: false,
    by_table: || true,
};

/// A machine whose SSD holds `image`, started.
fn machine(image: &[u8]) -> &'static Machine {
    let m: &'static Machine = Box::leak(Box::default());
    m.image.replace(image.to_vec());
    m.size.set(Some(image.len() as u64 / 4096));
    let memory = SartMemory::new(Sart::probe(Dev(m), b"apple,t6000-sart").unwrap(), m.frames());
    let chip = AnsModel::select(b"apple,t8132-nvme-ans2").unwrap();
    let mut s = Sectors::new(Ans::new(Dev(m), Dev(m), chip, memory, NOW.get()).unwrap());
    assert_eq!(s.start(clock), Ok(()));
    SSD.set(Some(s));
    m
}

fn seen() -> Answer {
    answer(&ROW, None)
}

fn a_nonos_disk() -> Vec<u8> {
    with_magic(disk_of(8, &IN_BLOCKS))
}

#[test]
fn a_disk_is_the_same_through_the_controller() {
    let [store, plan, data] = IN_BLOCKS;
    let sets: [(&[Part], bool); 5] = [
        (&IN_BLOCKS, true),
        (&[(OTHER, 8, 20), store, plan, data], true),
        (&[(OTHER, 8, 1000)], false),
        (&[store, plan], false),
        (&[store, plan, data, (data.0, 1002, 1003)], false),
    ];
    for (parts, ours) in sets {
        let image = with_magic(disk_of(8, parts));
        machine(&image);
        let found = seen();
        assert_eq!(found, check::drive(&image, true, None), "{}", parts.len());
        assert_eq!(matches!(found, Answer::Kept { named: true, .. }), ours, "{}", parts.len());
    }
}

/// The first header, its array, the backup header and the store, each in a
/// block that cannot be read.
#[test]
fn a_bad_block_in_the_way_is_never_taken_for_a_table() {
    let image = a_nonos_disk();
    let m = machine(&image);
    let whole = seen();
    for lba in 0..image.len() as u64 / 4096 {
        m.bad.set(Some((lba, 0x281)));
        let found = seen();
        let refused = matches!(found, Answer::Refused(_) | Answer::Unplaced | Answer::Absent);
        assert!(found == whole || refused, "block {lba}: {found:?}");
    }
    m.bad.set(Some((IN_BLOCKS[0].1, 0x281)));
    assert_ne!(seen(), whole, "a store that cannot be read");
}

/// Lost at the start of a look, or at any later read of it: a stopped driver
/// is not this disk (`found.rs`), and it stays so.
#[test]
fn an_ssd_lost_on_the_way_is_no_disk() {
    use Break::{Silent, Status, WrongTag};
    const READ: u8 = 2;
    let image = a_nonos_disk();
    for broken in [Silent(READ), Status(READ), WrongTag(READ)] {
        machine(&image).broken.set(Some(broken));
        assert_eq!(seen(), Answer::Absent, "{broken:?}");
    }
    machine(&image);
    let before = READS.get();
    assert!(matches!(seen(), Answer::Kept { .. }));
    let reads = READS.get() - before;
    assert!(reads > 2, "{reads}");
    for n in 0..reads {
        CRASH.set(Some((machine(&image), READS.get() + n)));
        assert_eq!(seen(), Answer::Absent, "crashed in read {n} of {reads}");
        assert_eq!(seen(), Answer::Absent, "{n}: and the next time");
    }
}
