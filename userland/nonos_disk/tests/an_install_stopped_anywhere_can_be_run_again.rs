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

//! An install stopped after any step leaves a disk that the same install,
//! run again, finishes to the very bytes of one never stopped, and that
//! reads back. Over a disk that held Windows, so it also pins the cost of
//! a stop: after the first step only the primary header is gone, and the
//! backup copy of Windows is whole for firmware to restore; from the
//! second step until the new table goes down no table is there, old or new.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/gpt_check.rs"]
mod gpt_check;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/no_stick.rs"]
mod no_stick;
#[path = "common/windows_disk.rs"]
mod windows_disk;

use install_target::target;
use mem_disk::MemDisk;
use no_stick::NoStick;
use nonos_disk::MIN_DISK_SECTORS;
use nonos_disk::{install, verify, Install, InstallProgress, NoTools, Plan, Planned, StoreImage};

const T: u64 = MIN_DISK_SECTORS;

fn headers(disk: &MemDisk) -> [bool; 2] {
    [1, T - 1].map(|lba| &disk.read_sectors(lba, 1)[..8] == b"EFI PART")
}

#[test]
fn an_install_stopped_anywhere_can_be_run_again() {
    let f = files::files();
    let image = files::image(&f);
    let mut whole = windows_disk::windows_disk(T);
    install(&mut whole, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {}).unwrap();

    let plan = Plan::new(T, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
    let planned = Planned { plan, tools: None, without: Some(NoTools::Unlisted) };
    let mut session = Install::new(planned, target(windows_disk::windows_disk(T))).unwrap();
    let mut stops = Vec::new();
    loop {
        let progress = session.step(&mut NoStick, 1 << 20).unwrap();
        let stoppable = session.session().stoppable();
        let disk = &session.target_mut().disk;
        stops.push(disk.written.clone());
        match stops.len() {
            1 => assert_eq!(gpt_check::header(disk, T - 1).2, [0xD1; 16], "the backup of Windows"),
            n if stoppable => assert_eq!(headers(disk), [false; 2], "step {n}"),
            _ => {}
        }
        if let InstallProgress::Done(_) = progress {
            break;
        }
    }
    assert!(stops.len() > 8, "the install took {} steps", stops.len());
    for (i, written) in stops.into_iter().enumerate() {
        let mut again = MemDisk { sectors: T, written };
        let r = install(&mut again, &image, StoreImage::empty(), entropy::ENTROPY, &mut |_| {});
        let r = r.unwrap_or_else(|e| panic!("run again after step {}: {e:?}", i + 1));
        assert!(verify(&mut again, &r, &mut |_| {}).is_ok(), "reads back after step {}", i + 1);
        assert!(again.written == whole.written, "after step {}: not the bytes of one", i + 1);
    }
}
