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

//! The disk plan and the key header are sectors 0 and 1 of the plan
//! partition, one block on a drive of 4096-byte LBAs. A write of either,
//! through the NVMe client as it ships, is one command of one block, and the
//! power may go at any byte of it: the other sector stays as it was.

extern crate alloc;

use std::cell::{Cell, RefCell};

thread_local! {
    static DRIVE: RefCell<drive::Drive> = RefCell::new(drive::Drive::default());
    static GENERATION: Cell<u64> = const { Cell::new(1) };
}

mod services {
    pub mod lifecycle {
        pub mod transport {
            use core::sync::atomic::{AtomicU32, Ordering};

            pub fn next_request_id(seq: &AtomicU32) -> u32 {
                seq.fetch_add(1, Ordering::Relaxed)
            }

            pub fn lock_yielding<T>(m: &spin::Mutex<T>) -> spin::MutexGuard<'_, T> {
                m.lock()
            }
        }
    }
}

mod log {
    macro_rules! quiet {
        ($($t:tt)*) => {{ let _ = format_args!($($t)*); }};
    }
    pub(crate) use quiet as warn;
}

#[path = "../fuzz/fuzz_targets/nvme_write_mount.rs"]
mod hardware;

#[path = "../fuzz/fuzz_targets/nvme_write_drive.rs"]
mod drive;

const PLAN_SECTOR: u64 = 245_760;
const LBA: u64 = PLAN_SECTOR / 8;

/// Whether a command wrote, its first block and how many it took.
type Command = (bool, u64, u32);

/// The shared block before and after a write of sector `index`, and the
/// commands the client sent.
fn written(index: u64) -> (Vec<u8>, Vec<u8>, Vec<Command>) {
    let before: Vec<u8> = (0..4096u32).map(|i| (i / 512 + 1) as u8).collect();
    let mut d = drive::Drive::new(4096, 0, &[]);
    d.kept.insert(LBA, before.clone());
    DRIVE.with(|x| *x.borrow_mut() = d);
    hardware::write_blocks(PLAN_SECTOR + index, &[0xEE; 512]).expect("a write");
    let d = DRIVE.with(|x| std::mem::take(&mut *x.borrow_mut()));
    assert_eq!(d.kept.keys().collect::<Vec<_>>(), [&LBA], "another block was written");
    (before, d.kept[&LBA].clone(), d.commands)
}

#[test]
fn a_sector_of_the_shared_block_is_written_by_one_command_of_one_block() {
    for index in [0, 1] {
        let (_, after, commands) = written(index);
        assert_eq!(commands, [(false, LBA, 1), (true, LBA, 1)]);
        let at = index as usize * 512;
        assert!(after[at..at + 512].iter().all(|&b| b == 0xEE));
    }
}

#[test]
fn a_cut_at_any_byte_leaves_the_other_sector_as_it_was() {
    for index in [0usize, 1] {
        let (before, after, _) = written(index as u64);
        for cut in 0..=4096 {
            let torn = [&after[..cut], &before[cut..]].concat();
            let back = [&before[..cut], &after[cut..]].concat();
            for left in [torn, back] {
                for sector in (0..8).filter(|&s| s != index) {
                    let at = sector * 512;
                    assert_eq!(left[at..at + 512], before[at..at + 512], "{index} cut at {cut}");
                }
            }
        }
    }
}

#[test]
fn a_cut_between_sectors_leaves_the_old_or_the_new_one() {
    for index in [0usize, 1] {
        let (before, after, _) = written(index as u64);
        let own = index * 512..index * 512 + 512;
        for cut in (0..=4096).step_by(512) {
            let torn = [&after[..cut], &before[cut..]].concat();
            let left = &torn[own.clone()];
            assert!(
                left == &before[own.clone()] || left == &after[own.clone()],
                "{index} at {cut}"
            );
        }
    }
}
