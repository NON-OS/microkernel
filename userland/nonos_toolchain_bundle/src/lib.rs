// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `nonos-tc/1` bundle a toolchain ships in (adr/0024): a header, a
//! table of paths sorted and unique, the bytes of each file, and a hash of
//! every 64 KiB of all three, so every byte is checked before it is served.

#![no_std]

extern crate alloc;

mod ceiling;
mod check;
mod chunk_hash;
mod entry;
mod error;
mod hash_budget;
mod header;
mod index;
mod layout;
mod meet;
mod meet_error;
mod name;
mod path;
mod program;
mod record;
mod record_bytes;
mod region;
mod region_error;
mod region_write;
mod start_error;
mod start_row;
mod start_span;
mod starts;
mod table;
mod table_budget;
mod write;

pub use ceiling::REGION_CEILING;
pub use chunk_hash::chunk_hash;
pub use entry::Entry;
pub use error::BundleError;
pub use hash_budget::{hash_bytes, HASH_BUDGET};
pub use header::table_len;
pub use index::Index;
pub use layout::{
    Kind, Mode, ALIGN, CHUNK, ENTRY_LEN, HASH_LEN, HEADER_LEN, MAGIC, MAX_CHUNKS, MAX_ENTRIES,
    VERSION,
};
pub use meet::{meet, Given};
pub use meet_error::MeetError;
pub use name::Name;
pub use program::{Program, PROGRAM_MAX};
pub use record::Record;
pub use record_bytes::{parse_records, records_file, MAX_BUNDLES, RECORD_LEN};
pub use region::{bundle_len, parse_list, Placed, LIST_LEN, LIST_MAGIC, LIST_VERSION};
pub use region_error::RegionError;
pub use region_write::lay_out;
pub use start_error::StartsError;
pub use start_row::{StartRow, START_ALIGN, START_IMAGE_MAX, START_ROW_LEN};
pub use start_span::{start_span, START_BOUNCE};
pub use starts::{
    parse_starts, write_starts, MAX_STARTS, STARTS_HEADER_LEN, STARTS_MAGIC, STARTS_VERSION,
};
pub use table::Table;
pub use table_budget::{table_bytes, TABLE_BUDGET};
pub use write::{write, Item};
