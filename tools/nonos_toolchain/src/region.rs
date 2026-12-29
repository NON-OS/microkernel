// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `NONOS-TOOLS` partition and the records file built from a set of
//! bundle files, each checked whole before it is placed.

use nonos_toolchain_bundle::{lay_out, parse_records, records_file, Record};

use crate::budget::CEILING;
use crate::error::PackError;

/// The partition holding `bundles`: the list, then each bundle on the
/// boundary after it, sorted by name, no longer than the ceiling.
///
/// # Errors
///
/// As `region_under`.
pub fn region(bundles: &[Vec<u8>]) -> Result<Vec<u8>, PackError> {
    region_under(bundles, CEILING)
}

/// The partition holding `bundles`, no longer than `ceiling`.
///
/// # Errors
///
/// `PackError::Bundle` for a file that is not a bundle,
/// `PackError::Region` for a set the list cannot hold, or
/// `PackError::OverCeiling` for a region past `ceiling`.
pub fn region_under(bundles: &[Vec<u8>], ceiling: u64) -> Result<Vec<u8>, PackError> {
    let mut sorted = with_records(bundles)?;
    sorted.sort_by(|a, b| a.0.name.as_str().cmp(b.0.name.as_str()));
    let records: Vec<Record> = sorted.iter().map(|(r, _)| *r).collect();
    let (list, placed, len) = lay_out(&records)?;
    if len > ceiling {
        return Err(PackError::OverCeiling { size: len, ceiling });
    }
    let mut out = list;
    for (p, (_, file)) in placed.iter().zip(&sorted) {
        out.resize(usize::try_from(p.start).map_err(|_| PackError::TooLarge(p.start))?, 0);
        out.extend_from_slice(file);
    }
    out.resize(usize::try_from(len).map_err(|_| PackError::TooLarge(len))?, 0);
    Ok(out)
}

/// The records file of `bundles`, which the kernel bakes.
///
/// # Errors
///
/// `PackError::Bundle` for a file that is not a bundle, two of one name,
/// or more than a kernel holds records for.
pub fn records(bundles: &[Vec<u8>]) -> Result<Vec<u8>, PackError> {
    let records: Vec<Record> = with_records(bundles)?.into_iter().map(|(r, _)| r).collect();
    Ok(records_file(&records)?)
}

/// One records file of the records files `files`: what a kernel bakes when
/// its image lays bundles recorded apart. An empty file holds no record.
///
/// # Errors
///
/// `PackError::Bundle` for a file that is not a records file, two records
/// of one name, or more than a kernel holds records for.
pub fn join(files: &[Vec<u8>]) -> Result<Vec<u8>, PackError> {
    let mut all = Vec::new();
    for file in files {
        all.extend(parse_records(file)?);
    }
    Ok(records_file(&all)?)
}

fn with_records(bundles: &[Vec<u8>]) -> Result<Vec<(Record, &[u8])>, PackError> {
    bundles.iter().map(|b| Ok((Record::of(b)?, b.as_slice()))).collect()
}
