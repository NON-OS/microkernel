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

//! A disk that stops answering, or a write that lands with an error, is
//! not called a swapped disk: the install answers the error the driver
//! gave, and the same for good. A table sector answered done and lost is
//! a mismatch at that sector, not a swap.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/fail_disk.rs"]
mod fail_disk;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use fail_disk::{FailDisk, Fault, TIMED_OUT};
use install_target::{target, TestTarget};
use mem_disk::MemDisk;
use nonos_disk::{Install, SinkError, ToolsError, WriteError, MIN_DISK_SECTORS, TOOLS_SECTORS};

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

fn install(fault: Fault) -> Install<'static, TestTarget<FailDisk>> {
    let image = files::image(Box::leak(Box::new(files::files())));
    let t = target(FailDisk::new(MemDisk::new(TOTAL), fault));
    tools_started::started(t, &image, &mut tools_stick::stick())
}

fn stopped(mut install: Install<'static, TestTarget<FailDisk>>) -> WriteError {
    let mut stick = tools_stick::stick();
    let e = install_run::run(&mut install, &mut stick).err().expect("the install stops");
    assert_eq!(install.step(&mut stick, 1 << 22).err(), Some(e), "for good");
    e
}

fn timed_out(e: WriteError) -> bool {
    let out = SinkError(TIMED_OUT);
    matches!(e, WriteError::Sink(s) | WriteError::Tools(ToolsError::Sink(s)) if s == out)
}

#[test]
fn a_disk_that_stops_answering_keeps_its_error() {
    let mut whole = install(Fault::StallAt(usize::MAX));
    install_run::run(&mut whole, &mut tools_stick::stick()).expect("the install with no fault");
    let writes = whole.target_mut().disk.writes;
    for at in 1..=writes {
        let e = stopped(install(Fault::StallAt(at)));
        assert!(timed_out(e), "stalled at write {at}: {e:?}");
    }
}

#[test]
fn a_write_that_lands_with_an_error_keeps_its_error() {
    for nth in [1, 2] {
        let e = stopped(install(Fault::LandsAt { lba: 0, nth }));
        assert!(timed_out(e), "write {nth} to sector 0: {e:?}");
    }
    let e = stopped(install(Fault::LandsRestGone { lba: 0, nth: 2 }));
    assert!(timed_out(e), "the protective MBR, then no other sector read: {e:?}");
    for nth in [1, 2] {
        let e = stopped(install(Fault::LandsAt { lba: TOTAL - 1, nth }));
        assert!(
            timed_out(e),
            "write {nth} to the last sector, the backup header the second: {e:?}"
        );
    }
}

#[test]
fn a_table_sector_lost_is_a_mismatch_not_a_swap() {
    let backup = TOTAL - 1;
    let e = stopped(install(Fault::DropsAt { lba: backup, nth: 2 }));
    assert_eq!(e, WriteError::Mismatch { lba: backup }, "the backup header lost");
    let e = stopped(install(Fault::DropsAt { lba: 2, nth: 1 }));
    assert_eq!(e, WriteError::Mismatch { lba: 2 }, "the primary array lost");
}
