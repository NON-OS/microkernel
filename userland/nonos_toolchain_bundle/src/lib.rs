// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `nonos-tc/1` bundle a toolchain ships in (adr/0024): a header, a
//! table of paths sorted and unique, the bytes of each file, and a hash of
//! every 64 KiB of all three, so every byte is checked before it is served.

#![no_std]

extern crate alloc;

mod check;
mod entry;
mod error;
mod header;
mod index;
mod layout;
mod name;
mod path;
mod record;
mod write;

pub use entry::Entry;
pub use error::BundleError;
pub use header::table_len;
pub use index::Index;
pub use layout::{
    Kind, Mode, ALIGN, CHUNK, ENTRY_LEN, HASH_LEN, HEADER_LEN, MAGIC, MAX_CHUNKS, MAX_ENTRIES,
    VERSION,
};
pub use name::Name;
pub use record::Record;
pub use write::{write, Item};
