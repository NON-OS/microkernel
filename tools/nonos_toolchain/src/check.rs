// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A stick or installed disk image read the way its kernel and vfs read
//! the tools partition (adr/0024), read only: the one partition of the
//! tools type, its list against the records the kernel bakes, each chunk
//! hash against the root, each chunk against its hash, and the table vfs
//! mounts. A booted kernel that lists a bundle yet serves none of it says
//! little on its own; an image that passes here puts the fault in the
//! booted read path, not in the bytes on the disk.

use std::fs::File;
use std::path::Path;

use nonos_toolchain_bundle::{parse_list, parse_records, table_len, Placed, Table};
use nonos_toolchain_bundle::{HASH_LEN, HEADER_LEN, LIST_LEN, TABLE_BUDGET};

use crate::error::PackError;
use crate::gpt::Table as Gpt;
use crate::sectors::{read_at, SECTOR};
use crate::stick::TOOLS_TYPE;

/// One bundle the image serves, every byte of it checked.
#[derive(Debug, PartialEq, Eq)]
pub struct Served {
    pub name: String,
    /// Bytes from the start of the partition.
    pub start: u64,
    pub chunks: u64,
    pub entries: u32,
}

/// The bundles `image` serves to a kernel that bakes `baked`, with the
/// first and last sector of its tools partition.
///
/// # Errors
///
/// The first step its kernel or vfs would refuse, or a failed read.
pub fn check(image: &Path, baked: &[u8]) -> Result<(u64, u64, Vec<Served>), PackError> {
    let records = parse_records(baked)?;
    let mut img = File::open(image).map_err(|e| PackError::io(image, &e))?;
    let len = img.metadata().map_err(|e| PackError::io(image, &e))?.len();
    let gpt = Gpt::read(&mut img, len / SECTOR)?;
    let mut tools = gpt.used().filter(|u| u.1 == TOOLS_TYPE).map(|u| (u.2, u.3));
    let (first, last) = tools.next().ok_or(PackError::Table("tools partitions", 0))?;
    if tools.next().is_some() {
        return Err(PackError::Table("tools partitions past one, the second ending at", last));
    }
    let sectors = last.checked_sub(first).and_then(|n| n.checked_add(1));
    let bytes = sectors.and_then(|n| n.checked_mul(SECTOR));
    let bytes = bytes.ok_or(PackError::Table("tools partition ending at", last))?;
    let page = read_at(&mut img, first, LIST_LEN)?;
    let placed = parse_list(&page, bytes, &records)?;
    let served = placed.iter().map(|p| bundle(&mut img, first, p)).collect::<Result<_, _>>()?;
    Ok((first, last, served))
}

/// Bytes `from..from + len` of the bundle `p`, its partition at `first`.
fn bytes_of(
    img: &mut File,
    first: u64,
    p: &Placed,
    from: u64,
    len: u64,
) -> Result<Vec<u8>, PackError> {
    let at = p.start.checked_add(from).ok_or(PackError::TooLarge(from))?;
    let lba = first.checked_add(at / SECTOR).ok_or(PackError::TooLarge(at))?;
    let skip = usize::try_from(at % SECTOR).map_err(|_| PackError::TooLarge(at))?;
    let want = usize::try_from(len).map_err(|_| PackError::TooLarge(len))?;
    let got = read_at(img, lba, skip.checked_add(want).ok_or(PackError::TooLarge(len))?)?;
    Ok(got.get(skip..).unwrap_or_default().to_vec())
}

fn bundle(img: &mut File, first: u64, p: &Placed) -> Result<Served, PackError> {
    let r = &p.record;
    let name = r.name.as_str().to_owned();
    let unserved = |step, at| PackError::Unserved { name: name.clone(), step, at };
    let count = r.chunk_count();
    let len = count.checked_mul(HASH_LEN as u64).ok_or(PackError::TooLarge(count))?;
    let hashes = bytes_of(img, first, p, r.hashes_at()?, len)?;
    r.check_hashes(&hashes).map_err(|_| unserved("its chunk hashes, against its root", 0))?;
    for i in 0..count {
        let span = r.chunk_span(i).ok_or(PackError::TooLarge(i))?;
        let chunk = bytes_of(img, first, p, span.start, span.end - span.start)?;
        r.check_chunk(&hashes, i, &chunk).map_err(|_| unserved("its chunk", i))?;
    }
    let header = bytes_of(img, first, p, 0, HEADER_LEN as u64)?;
    let need = u64::try_from(table_len(&header)?).map_err(|_| PackError::TooLarge(0))?;
    if need > TABLE_BUDGET {
        return Err(unserved("its table, past the budget vfs mounts it in", need));
    }
    let table = bytes_of(img, first, p, 0, need)?;
    let table = Table::parse(table, r.body_len)?;
    if table.index().name() != &r.name {
        return Err(unserved("its header, naming another bundle", 0));
    }
    Ok(Served { name, start: p.start, chunks: count, entries: table.index().len() })
}

/// `check` as the command prints it: the partition, then one line a
/// bundle.
///
/// # Errors
///
/// The refusal of `check`, as text.
pub fn check_line(image: &str, baked: &str) -> Result<(), String> {
    let records = std::fs::read(baked).map_err(|e| format!("check: {baked}: {e}"))?;
    let (first, last, served) = check(Path::new(image), &records).map_err(|e| e.to_string())?;
    println!("tools {first} {last}");
    for s in &served {
        println!("served {} start {} chunks {} entries {}", s.name, s.start, s.chunks, s.entries);
    }
    Ok(())
}
