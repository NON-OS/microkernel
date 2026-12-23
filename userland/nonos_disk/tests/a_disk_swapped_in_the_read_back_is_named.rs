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

//! A disk swapped in while an install reads back, smaller or not, is
//! named a swap, not a failed read-back of the disk chosen, and the
//! install answers it for good; a sector of the disk chosen that reads
//! back wrong stays a mismatch, the backup GPT header among them.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/no_stick.rs"]
mod no_stick;
#[path = "common/swap_disk.rs"]
mod swap_disk;

use install_target::{target, TestTarget};
use mem_disk::MemDisk;
use nonos_disk::{BlockSink, Install, NoTools, Plan, Planned, Receipt, StoreImage, Verifier};
use nonos_disk::{WriteError, MIN_DISK_SECTORS};
use swap_disk::SwapDisk;

const TOTAL: u64 = MIN_DISK_SECTORS;

type Done = (Install<'static, TestTarget<SwapDisk>>, Box<Receipt<'static>>);

fn installed() -> Done {
    installed_beside(TOTAL)
}

/// Installed to a disk of `TOTAL` sectors, with one of `other` sectors to
/// swap in.
fn installed_beside(other: u64) -> Done {
    let image = files::image(Box::leak(Box::new(files::files())));
    let plan = Plan::new(TOTAL, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
    let planned = Planned { plan, tools: None, without: Some(NoTools::Unlisted) };
    let disk = SwapDisk::new(MemDisk::new(TOTAL), MemDisk::new(other), usize::MAX);
    let mut install = Install::new(planned, target(disk)).unwrap();
    install.target_mut().disk.armed = true;
    let receipt = install_run::run(&mut install, &mut no_stick::NoStick).expect("installed");
    (install, receipt)
}

fn read_back(install: &mut Install<'static, TestTarget<SwapDisk>>, r: &Receipt) -> WriteError {
    let mut v = Verifier::new(r);
    for _ in 0..1_000_000 {
        match install.verify_step(&mut v, 1 << 22) {
            Ok(true) => {}
            Ok(false) => panic!("the read-back passed"),
            Err(e) => return e,
        }
    }
    panic!("the read-back never ended")
}

#[test]
fn a_disk_swapped_in_the_read_back_is_named() {
    let (mut install, receipt) = installed_beside(TOTAL / 2);
    let swap = &mut install.target_mut().disk;
    swap.after = swap.writes;
    let e = read_back(&mut install, &receipt);
    assert_eq!(e, WriteError::TargetChanged, "a smaller disk, its end unread");
    let (mut install, receipt) = installed();
    let swap = &mut install.target_mut().disk;
    swap.after = swap.writes;
    assert_eq!(read_back(&mut install, &receipt), WriteError::TargetChanged);
    assert_eq!(install.stopped(), Some(WriteError::TargetChanged));
    let mut v = Verifier::new(&receipt);
    let again = install.verify_step(&mut v, 1 << 22);
    assert_eq!(again, Err(WriteError::TargetChanged), "for good");
}

#[test]
fn a_bad_sector_of_the_disk_chosen_stays_a_mismatch() {
    for lba in [receipt_esp(), TOTAL - 1] {
        let (mut install, receipt) = installed();
        install.target_mut().disk.a.write_at(lba, &[0xA5; 512]).unwrap();
        let e = read_back(&mut install, &receipt);
        assert_eq!(e, WriteError::Mismatch { lba }, "sector {lba}");
        assert_eq!(install.stopped(), None, "the read-back advice holds at {lba}");
    }
}

fn receipt_esp() -> u64 {
    installed().1.layout.esp.first + 100
}
