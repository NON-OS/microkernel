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
//! The work listings the meter bought outright, on disk and sealed, so a
//! file planted under the name is never read as a purchase. A file that
//! does not open is EIO, never an empty table: the orders it held were
//! paid for, and the gate of the market needs them to install again.

use alloc::vec::Vec;

use nonos_nox_meter::buy::{decode_owned, encode_owned, with_owned, Owned};
use nonos_nox_meter::buy::{MAX_OWNED, OWNED_FILE_LEN};
use nonos_payment_proto::{EAGAIN, EINVAL, EIO, ENFILE};
use nonos_vault::OVERHEAD;

use crate::disk::{self, Loaded, BOUGHT_PATH};
use crate::keys::{open_record, seal_record};

const RECORD: &[u8] = b"meter.bought";

pub fn bought() -> Result<Vec<Owned>, i32> {
    match disk::load(BOUGHT_PATH, OWNED_FILE_LEN + OVERHEAD) {
        Loaded::Silent => Err(EAGAIN),
        Loaded::Absent => Ok(Vec::new()),
        Loaded::Bytes(b) => decode_owned(&open_record(RECORD, &b)?).ok_or(EIO),
    }
}

/// Keep `o` in place of any earlier purchase of its listing; ENFILE when
/// MAX_OWNED other listings are kept already.
pub fn keep_bought(o: Owned) -> Result<(), i32> {
    let all = with_owned(&bought()?, o, MAX_OWNED).ok_or(ENFILE)?;
    let plain = encode_owned(&all).ok_or(EINVAL)?;
    disk::save(BOUGHT_PATH, &seal_record(RECORD, &plain)?)
}
