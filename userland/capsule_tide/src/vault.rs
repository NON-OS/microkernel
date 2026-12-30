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
//! Sleeping sessions' caches kept on the data volume: each image fed as a
//! file whose length and SHA-256 are known before the first byte, so the
//! volume links it only whole and unchanged, then read back when the
//! session wakes and removed once it is awake.

use crate::text::sleep_name;
use alloc::vec::Vec;
use nonos_hash::sha256;
use nonos_libc::data::{mk_data_feed, mk_data_feed_begin, mk_data_feed_end, mk_data_remove};
use nonos_libc::{mk_data_read, mk_data_stat};
use tide_engine::engine::Vault;
use tide_engine::tide::IoError;

mod read;

/// The most one feed call takes.
const CHUNK: usize = 1 << 20;

pub struct VolumeVault;

impl Vault for VolumeVault {
    fn put(&mut self, key: u64, bytes: &[u8]) -> Result<(), IoError> {
        let (n, digest) = (sleep_name(key), sha256(bytes));
        let from = mk_data_feed_begin(&n, &digest, bytes.len() as u64, false);
        let from = usize::try_from(from).map_err(|_| IoError::Device)?;
        for chunk in bytes.get(from..).ok_or(IoError::Device)?.chunks(CHUNK) {
            if mk_data_feed(chunk) < 0 {
                return Err(IoError::Device);
            }
        }
        match mk_data_feed_end(false) {
            n if n == bytes.len() as i64 => Ok(()),
            _ => Err(IoError::Device),
        }
    }

    fn read(&mut self, key: u64) -> Result<Vec<u8>, IoError> {
        let n = sleep_name(key);
        let len = usize::try_from(mk_data_stat(&n)).map_err(|_| IoError::Device)?;
        read::whole(len, |at, into| mk_data_read(&n, at, into))
    }

    fn remove(&mut self, key: u64) -> Result<(), IoError> {
        match mk_data_remove(&sleep_name(key)) {
            n if n < 0 => Err(IoError::Device),
            _ => Ok(()),
        }
    }
}
