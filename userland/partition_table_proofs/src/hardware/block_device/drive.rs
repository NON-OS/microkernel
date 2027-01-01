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

//! A drive in memory as a row of the block layer: an image, and whether only
//! its table may place NONOS on it. One drive per thread, since a row holds
//! plain functions.

use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use super::backend::Backend;
use super::disk::Disk;
use super::found::Found;
use super::gpt::{Booted, Extent, Places};
use super::identify::identify;
use super::seen::Seen;
use super::BlockDeviceError as E;

const SECTOR: usize = 512;

std::thread_local! {
    static IMAGE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static BY_TABLE: Cell<bool> = const { Cell::new(false) };
}

fn read(_: u32, lba: u64, out: &mut [u8]) -> Result<(), E> {
    let from = (lba as usize).checked_mul(SECTOR).ok_or(E::OutOfRange)?;
    let to = from.checked_add(out.len()).ok_or(E::OutOfRange)?;
    IMAGE.with_borrow(|i| i.get(from..to).map(|b| out.copy_from_slice(b)).ok_or(E::OutOfRange))
}

fn write(_: u32, lba: u64, data: &[u8]) -> Result<(), E> {
    let from = lba as usize * SECTOR;
    IMAGE.with_borrow_mut(|i| {
        let to = i.get_mut(from..from + data.len()).ok_or(E::OutOfRange)?;
        to.copy_from_slice(data);
        Ok(())
    })
}

static ROW: Disk = Disk {
    shown: |_| "the drive",
    capacity: |_| Ok(IMAGE.with_borrow(|i| (i.len() / SECTOR) as u64)),
    read,
    write,
    fits: |_| true,
    copy_answers: false,
    by_table: || BY_TABLE.get(),
};

pub(crate) fn backend() -> Backend {
    Backend::of(&ROW, 0)
}

/// What the drive holds now, and a way to change it behind the block layer.
pub(crate) fn image<T>(f: impl FnOnce(&mut Vec<u8>) -> T) -> T {
    IMAGE.with_borrow_mut(f)
}

/// What the block layer made of a drive.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Answer {
    /// The NONOS disk; `named` when its table placed it, `boot` when its
    /// table holds the partition of the loader.
    Kept {
        places: Places,
        tools: Option<Extent>,
        boot: bool,
        named: bool,
    },
    /// Its table does not place NONOS and nothing may stand in for it.
    Unplaced,
    /// Another reason not to use it.
    Absent,
    Refused(E),
}

/// What the block layer makes of `image`; `by_table`: only its own table may
/// place NONOS on it.
pub(crate) fn asked(image: &[u8], by_table: bool, loader: Option<&Booted>) -> Answer {
    IMAGE.set(image.to_vec());
    BY_TABLE.set(by_table);
    answer(&ROW, loader)
}

/// What the block layer makes of the drive of a row.
pub(crate) fn answer(row: &'static Disk, loader: Option<&Booted>) -> Answer {
    match identify(Backend::of(row, 0), loader) {
        (Found::Layout { places, tools, boot }, seen) => {
            let named = matches!(seen, Seen::At { gpt: true, .. });
            Answer::Kept { places, tools, boot, named }
        }
        (Found::Absent, Seen::Unplaced(_)) => Answer::Unplaced,
        (Found::Absent, _) => Answer::Absent,
        (Found::Refused(e), _) => Answer::Refused(e),
    }
}
