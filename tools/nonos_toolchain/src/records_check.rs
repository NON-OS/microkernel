// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The records of the bundles a stick carries held to the records its
//! kernel bakes: a kernel serves only the bundles it holds a root for, so
//! a stick whose bundles differ would carry a region that serves nothing.

use nonos_toolchain_bundle::{parse_records, Record};

use crate::error::PackError;

pub(crate) fn same_records(baked: &[u8], made: &[u8]) -> Result<(), PackError> {
    if baked == made {
        return Ok(());
    }
    let kernel =
        parse_records(baked).map_err(|e| PackError::Records(format!("kernel file: {e}")))?;
    let made = parse_records(made).map_err(|e| PackError::Records(format!("bundles: {e}")))?;
    let differ = |(k, m): (&Record, &Record)| k != m;
    match kernel.iter().zip(&made).find(|&p| differ(p)) {
        Some((k, _)) => Err(PackError::Records(k.name.as_str().to_owned())),
        None => Err(PackError::Records(format!("{} records against {}", kernel.len(), made.len()))),
    }
}
