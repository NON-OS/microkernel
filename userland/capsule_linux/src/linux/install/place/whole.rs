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

//! A program or library in pieces, vouched once it is whole: a piece is
//! not an ELF the machine can mint for, so the trailer a mapping proves
//! the file by is minted over the whole when its last piece is in, read
//! back from the packs and held to the digest of the whole. The LLVM library
//! of rust is 189 MB, more than an install's heap has in one run once the
//! index and a pack are in it, so the whole is in pages of its own, as a
//! run's mapping of it is (call/mem/map_exec_held.rs). Until it is whole,
//! or past what a run maps, it has no trailer, and no page of it is mapped
//! executable.

use alloc::format;

use nonos_libc::slice::bytes::debug_line;

use super::super::record::vouch::vouch_elf;
use crate::linux::call::mem::map_exec_held::read_held;
use crate::linux::file::pack::{paged, read_pages, stat};
use crate::linux::file::{key, store_open};
use crate::linux::program_max::PROGRAM_MAX;

/// Vouch for the file in pieces at `at` if every piece of it is now in.
pub(super) fn vouch(at: &[u8]) {
    let Some((size, false)) = stat(at) else { return };
    if size > u64::from(PROGRAM_MAX) {
        let at = alloc::string::String::from_utf8_lossy(at);
        say(&format!("[LINUX] {at}: {size} bytes in pieces, past what a run maps executable\n"));
        return;
    }
    // A piece still to come is no whole yet: it is vouched when that lands.
    let Some((_, id)) = paged(at) else { return };
    if read_pages(at, &id, 0..1).is_err() {
        return;
    }
    let whole = store_open(&key(at))
        .and_then(|mut file| read_held(size, |offset, len| file.read_window(offset, len)));
    match whole {
        Ok(whole) if blake3::hash(&whole).as_bytes()[..id.len()] == id => vouch_elf(at, &whole),
        Ok(_) => unvouched(at, size, "it is not its digest"),
        Err(why) => unvouched(at, size, why),
    }
}

fn unvouched(at: &[u8], size: u64, why: &str) {
    let at = alloc::string::String::from_utf8_lossy(at);
    say(&format!("[LINUX] {at}: {size} bytes in pieces not vouched for: {why}\n"));
}

fn say(line: &str) {
    let _ = debug_line(line.as_ref());
}
