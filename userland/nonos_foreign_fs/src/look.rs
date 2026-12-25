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

//! What a drive someone plugged in holds, before anything is read from it
//! or written to it: the first volume this crate reads, with its format,
//! its label and where it lies, or why there is none.
//!
//! A drive with a partition table is looked at partition by partition, in
//! table order; one without is looked at whole. A partition whose bytes
//! match no format here is passed over. A drive with none that matches is
//! `Unknown`; one where a format matched but its volume does not add up,
//! its root directory does not list, or it uses a feature this crate
//! leaves alone, is `Unreadable` with that error. So is one with no format
//! read here whose MBR names a partition past the end of the drive. A caller writes to neither, and writes to a `Volume` only when
//! its format is one this crate writes (`Format::writes`).

use alloc::string::String;
use alloc::vec::Vec;

use crate::check::Health;
use crate::exfat::ExFat;
use crate::ext4::Ext4;
use crate::fat::{Fat, Width};
use crate::ntfs::Ntfs;
use crate::part::{partitions, Window};
use crate::{FsError, Sectors};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Fat12,
    Fat16,
    Fat32,
    ExFat,
    Ext4,
    Ntfs,
}

impl Format {
    /// The name a person knows the format by.
    pub const fn name(self) -> &'static str {
        match self {
            Format::Fat12 => "FAT12",
            Format::Fat16 => "FAT16",
            Format::Fat32 => "FAT32",
            Format::ExFat => "exFAT",
            Format::Ext4 => "ext4",
            Format::Ntfs => "NTFS",
        }
    }

    /// Whether this crate writes the format: NTFS is read only.
    pub const fn writes(self) -> bool {
        !matches!(self, Format::Ntfs)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub format: Format,
    /// The label its tool wrote, or None (`crate::label`).
    pub label: Option<String>,
    /// Its first sector on the drive and its length in sectors.
    pub first: u64,
    pub sectors: u64,
    /// What a read through it found (crate::check): FAT and exFAT volumes
    /// are walked, other formats are left unchecked.
    pub health: Health,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Look {
    Volume(Volume),
    /// No partition, and not the whole drive, holds a format read here.
    Unknown,
    /// A format matched, but its volume did not read: the first error met.
    Unreadable(FsError),
}

/// What `dev` holds. Reads only.
pub fn look<S: Sectors>(dev: &mut S) -> Look {
    let extents: Vec<(u64, u64)> = match partitions(dev) {
        Ok(parts) if parts.is_empty() => Vec::from([(0, dev.count())]),
        Ok(parts) => parts.iter().map(|p| (p.first, p.sectors)).collect(),
        Err(e) => return Look::Unreadable(e),
    };
    let mut first_error = None;
    for (first, sectors) in extents {
        let Ok(mut window) = Window::new(&mut *dev, first, sectors) else { continue };
        match identify(&mut window) {
            Ok(Some((format, label))) => {
                let health = health_of(&mut window, format);
                return Look::Volume(Volume { format, label, first, sectors, health });
            }
            Ok(None) => {}
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    if first_error.is_none() && crate::part::reaches_past_end(dev) {
        return Look::Unreadable(FsError::Corrupt("partition past the end of the drive"));
    }
    first_error.map_or(Look::Unknown, Look::Unreadable)
}

type Found = Option<(Format, Option<String>)>;

/// What a read through the volume found, for the formats walked here.
fn health_of<S: Sectors>(dev: &mut S, format: Format) -> Health {
    let walked = match format {
        Format::ExFat => ExFat::mount(&mut *dev).map(|mut v| v.health()),
        Format::Fat12 | Format::Fat16 | Format::Fat32 => {
            Fat::mount(&mut *dev).map(|mut v| v.health())
        }
        Format::Ext4 | Format::Ntfs => Ok(Health::Unchecked),
    };
    walked.unwrap_or(Health::Unchecked)
}

/// The format of the volume at sector 0 of `dev` and its label; None when
/// it is none of them. Its root directory is listed too: a volume whose
/// root does not read would open as sound and fail at the first folder.
fn identify<S: Sectors>(dev: &mut S) -> Result<Found, FsError> {
    if let Some(mut v) = matched(ExFat::mount(&mut *dev))? {
        v.list("/")?;
        return Ok(Some((Format::ExFat, v.label())));
    }
    if let Some(mut v) = matched(Ntfs::mount(&mut *dev))? {
        v.list("/")?;
        return Ok(Some((Format::Ntfs, v.label())));
    }
    if let Some(mut v) = matched(Ext4::mount(&mut *dev))? {
        v.list("/")?;
        return Ok(Some((Format::Ext4, v.label())));
    }
    if let Some(mut v) = matched(Fat::mount(&mut *dev))? {
        v.list("/")?;
        let format = match v.width() {
            Width::Fat12 => Format::Fat12,
            Width::Fat16 => Format::Fat16,
            Width::Fat32 => Format::Fat32,
        };
        return Ok(Some((format, v.label())));
    }
    Ok(None)
}

/// A mount that found another format is no match; any other refusal is
/// this format's volume failing to read.
fn matched<V>(mounted: Result<V, FsError>) -> Result<Option<V>, FsError> {
    match mounted {
        Ok(v) => Ok(Some(v)),
        Err(FsError::NotThisFs) => Ok(None),
        Err(e) => Err(e),
    }
}
