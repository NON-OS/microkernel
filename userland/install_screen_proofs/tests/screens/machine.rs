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

//! A machine for the installer to stand on: its image and disks, the boot
//! the libc shim answers for.

use std::sync::LazyLock;

use install_screen_proofs::install::source::{Boot, Image};
use install_screen_proofs::install::state::{Choice, Screen, State};
use nonos_blk_client::{BlockDevice, Contents, Disk, Driver, Geometry, Identity};

static LOADER: LazyLock<Vec<u8>> = LazyLock::new(|| vec![1; 2_412_544]);
static KERNEL: LazyLock<Vec<u8>> = LazyLock::new(|| vec![2; 41_700_000]);

pub fn image() -> Image {
    Image {
        loader: &LOADER,
        kernel: &KERNEL,
        boot_trailer: &[3; 70_011],
        boot_root: &[4; 186],
        kernel_approval: None,
        floor_approval: None,
        firmware: &[],
    }
}

/// The fields of a disk's identity, padded as a drive pads them.
fn padded<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [b' '; N];
    out[..s.len()].copy_from_slice(s.as_bytes());
    out
}

pub fn disk(driver: Driver, model: &str, serial: &str, size: u64, contents: Contents) -> Disk {
    let geometry = Geometry::SECTORS;
    let device =
        BlockDevice { driver, instance: 0, unit: 0, port: 0, sectors: size / 512, geometry };
    let identity = Identity { model: padded(model), serial: padded(serial), emmc: false };
    Disk {
        driver,
        instance: 0,
        unit: 0,
        device: Some(device),
        size,
        block: 512,
        contents,
        identity: Some(identity),
        print: Some([7; 32]),
        fault: None,
        keep: None,
    }
}

/// The disk most cases are about.
pub fn samsung(contents: Contents) -> Disk {
    disk(Driver::Nvme, "Samsung SSD 990 PRO 1TB", "S6Z1NJ0W302817K", 1_000_204_886_016, contents)
}

pub fn disks(contents: Contents) -> Vec<Disk> {
    vec![
        samsung(contents),
        disk(
            Driver::Ahci,
            "WDC WD40EFRX-68N32N0",
            "WD-WCC7K4RL",
            4_000_787_030_016,
            Contents::Nonos,
        ),
    ]
}

/// The installer on `screen`, with those disks and nothing chosen.
pub fn state(screen: Screen) -> State {
    State {
        read: true,
        screen,
        disks: disks(Contents::OtherGpt),
        selected: 0,
        typed: Vec::new(),
        image: Some(image()),
        boot: Boot::read(),
        prepared: None,
        job: None,
        outcome: None,
        notice: None,
        raid: false,
        incomplete: false,
        looked: None,
        keep: None,
        choice: Choice::Erase,
        removal: None,
        installed: false,
        handover: None,
        owned: None,
        restart_refused: false,
        asking_off: false,
        off_refused: false,
    }
}
