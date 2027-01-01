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

//! Proving a file before any of its pages become executable.

use alloc::string::String;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use crate::linux::abi::errno;
use crate::linux::file::{key, store_open, store_read, store_stat};
use crate::linux::guest::{Guest, Kind};

use super::map_exec_held::{read_held, Held};
use super::map_whole::whole;

/// The same ceiling the exec path reads an image under.
const MAX_IMAGE: u32 = crate::linux::program_max::PROGRAM_MAX;

/// The bytes of `fd`'s file, if this machine has agreed to execute them, or
/// why not. The mapping is filled from these, not read again: a second read
/// could see a file rewritten after it was proved, and map those bytes
/// executable. They come from the descriptor's own stream when it can give
/// them whole (map_whole.rs), so a library the loader has just read is not
/// read again, and from the store otherwise; either way they are proved as
/// they are.
pub fn proven(guest: &mut Guest, fd: u64) -> Result<Held, &'static str> {
    let entry =
        guest.fds.get_mut(fd as usize).filter(|f| f.kind == Kind::File).ok_or("not a file")?;
    /*
     * A descriptor's path was normalised when it was opened, so it
     * needs no resolving here, only confining.
     */
    let at = entry.path.clone();
    let bytes = match whole(entry, MAX_IMAGE) {
        Some(bytes) => bytes,
        None => from_store(&at)?,
    };
    crate::linux::attest::verify(&at, &bytes)?;
    crate::linux::start_time::mapped();
    Ok(bytes)
}

/// The file read from the store, in pages of its own a window at a time
/// when the store says its size, else whole as before: a library is larger
/// than the heap of a run (map_exec_held.rs).
fn from_store(at: &[u8]) -> Result<Held, &'static str> {
    let k = key(at);
    match store_stat(&k) {
        Ok((size, _)) if size <= u64::from(MAX_IMAGE) => {
            let mut stream = store_open(&k)?;
            read_held(size, |offset, len| stream.read_window(offset, len))
        }
        _ => Ok(Held::Heap(store_read(&k, MAX_IMAGE)?)),
    }
}

/// The program at `at` for an exec, in pages of its own like a library: read
/// into the heap it was one allocation of its size, and the 42 MB of cc1
/// found no room in one piece beside what the rustc of the same build keeps
/// there. None when the store has no file there.
pub(in crate::linux) fn program(at: &[u8]) -> Result<Option<Held>, &'static str> {
    match store_stat(&key(at)) {
        Ok((_, false)) => from_store(at).map(Some),
        _ => Ok(None),
    }
}

/// Said for the first refusals of a run only: a guest that asks again and
/// again holds no line.
const SAY_MOST: u32 = 8;
static SAID: AtomicU32 = AtomicU32::new(0);

/// EPERM, said with the file and why: a loader prints only "Operation not
/// permitted", which tells the person nothing they can act on.
pub fn refused(guest: &Guest, fd: u64, why: &str) -> u64 {
    if SAID.fetch_add(1, Relaxed) < SAY_MOST {
        let path = guest.fds.get(fd as usize).map_or(&b"?"[..], |f| &f.path[..]);
        let shown: String =
            path.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '?' }).collect();
        let line = alloc::format!("[LINUX] {shown} is not mapped to run: {why}\n");
        crate::linux::start::say(line.as_bytes());
    }
    errno::fail(errno::EPERM)
}
