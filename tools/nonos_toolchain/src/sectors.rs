// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Whole sectors of an image read and written at an LBA, and the little
//! endian fields of the tables in them.

use std::io::{Read, Seek, SeekFrom, Write};

use crate::error::PackError;

pub(crate) const SECTOR: u64 = 512;

pub(crate) fn u64_at(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 8).and_then(|s| s.try_into().ok()).map_or(0, u64::from_le_bytes)
}

pub(crate) fn u32_at(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).and_then(|s| s.try_into().ok()).map_or(0, u32::from_le_bytes)
}

fn io(e: &std::io::Error) -> PackError {
    PackError::Io("stick".to_owned(), e.to_string())
}

pub(crate) fn read_at<F: Read + Seek>(
    img: &mut F,
    lba: u64,
    len: usize,
) -> Result<Vec<u8>, PackError> {
    let at = lba.checked_mul(SECTOR).ok_or(PackError::Table("lba", lba))?;
    let mut buf = vec![0u8; len];
    img.seek(SeekFrom::Start(at)).map_err(|e| io(&e))?;
    img.read_exact(&mut buf).map_err(|_| PackError::Table("short read at lba", lba))?;
    Ok(buf)
}

pub(crate) fn write_at<F: Write + Seek>(
    img: &mut F,
    lba: u64,
    bytes: &[u8],
) -> Result<(), PackError> {
    let at = lba.checked_mul(SECTOR).ok_or(PackError::Table("lba", lba))?;
    img.seek(SeekFrom::Start(at)).map_err(|e| io(&e))?;
    img.write_all(bytes).map_err(|e| io(&e))
}
