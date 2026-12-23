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

//! The recording disk. One disk per process, behind a lock, because the
//! cryptoblock it sits under keeps its window and held run in statics; a
//! test installs a disk, runs, and takes it back.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::hardware::block_device::BlockDeviceError;

pub const SECTOR: usize = 512;
pub type Sector = [u8; SECTOR];

/// One device request, as the volume sent it.
#[derive(Clone, Debug)]
pub enum Event {
    Write { lba: u64, sectors: Vec<Sector> },
    Flush,
}

#[derive(Clone, Default)]
pub struct Disk {
    pub sectors: u64,
    /// What a read sees: every write applied, flushed or not.
    pub image: HashMap<u64, Sector>,
    pub events: Vec<Event>,
    /// A device pulled out: once this many requests were sent, every
    /// request fails as a device that is gone, and nothing more lands.
    pub dies_at: Option<usize>,
}

static DISK: Mutex<Option<Disk>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Disk) -> R) -> Result<R, BlockDeviceError> {
    let mut held = DISK.lock().map_err(|_| BlockDeviceError::DeviceFailure)?;
    let disk = held.as_mut().ok_or(BlockDeviceError::Dead)?;
    if disk.dies_at.is_some_and(|n| disk.events.len() >= n) {
        return Err(BlockDeviceError::Dead);
    }
    Ok(f(disk))
}

pub fn install(disk: Disk) {
    *DISK.lock().unwrap_or_else(|e| e.into_inner()) = Some(disk);
}

pub fn take() -> Disk {
    DISK.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default()
}

pub fn sectors() -> u64 {
    with(|d| d.sectors).unwrap_or(0)
}

/// Whole sectors only, inside the disk: the bounds a driver holds.
fn span(d: &Disk, lba: u64, len: usize) -> Result<u64, BlockDeviceError> {
    if len == 0 || !len.is_multiple_of(SECTOR) {
        return Err(BlockDeviceError::InvalidArgument);
    }
    let count = (len / SECTOR) as u64;
    match lba.checked_add(count) {
        Some(end) if end <= d.sectors => Ok(count),
        _ => Err(BlockDeviceError::OutOfRange),
    }
}

pub fn read(lba: u64, out: &mut [u8]) -> Result<(), BlockDeviceError> {
    with(|d| {
        span(d, lba, out.len())?;
        for (i, chunk) in out.chunks_mut(SECTOR).enumerate() {
            match d.image.get(&(lba + i as u64)) {
                Some(s) => chunk.copy_from_slice(s),
                None => chunk.fill(0),
            }
        }
        Ok(())
    })?
}

pub fn write(lba: u64, bytes: &[u8]) -> Result<(), BlockDeviceError> {
    with(|d| {
        span(d, lba, bytes.len())?;
        let mut sectors = Vec::with_capacity(bytes.len() / SECTOR);
        for (i, chunk) in bytes.chunks(SECTOR).enumerate() {
            let mut s = [0u8; SECTOR];
            s.copy_from_slice(chunk);
            d.image.insert(lba + i as u64, s);
            sectors.push(s);
        }
        d.events.push(Event::Write { lba, sectors });
        Ok(())
    })?
}

/// How many requests the disk has taken: where a step's requests begin.
pub fn sent() -> usize {
    with(|d| d.events.len()).unwrap_or(0)
}

pub fn flush() -> Result<(), BlockDeviceError> {
    with(|d| d.events.push(Event::Flush))
}

/// Pull the device out once `n` more requests have been sent.
pub fn dies_after(n: usize) {
    if let Ok(mut held) = DISK.lock() {
        if let Some(d) = held.as_mut() {
            d.dies_at = Some(d.events.len() + n);
        }
    }
}
