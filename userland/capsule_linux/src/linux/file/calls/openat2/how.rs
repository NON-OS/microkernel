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

//! `open_how`: reads struct open_how, E2BIG past 4096 bytes or for nonzero tail bytes,
//! EINVAL for unknown flags, a stray mode or BENEATH with IN_ROOT, EAGAIN for CACHED.

/* struct open_how read and checked as Linux checks it. */

use crate::linux::abi::errno;
use crate::linux::guest::Guest;

use super::super::super::flags::O_CREAT;
use super::super::super::open::build_flags::refused;
use super::rules::{
    BENEATH, CACHED, IN_ROOT, NO_MAGICLINKS, NO_SYMLINKS, NO_XDEV, OPEN_HOW, TMPFILE, VALID,
};

/*
 * The flags, mode and RESOLVE_ rules of the struct open_how at `at`,
 * checked as Linux checks them.
 */
pub(super) fn open_how(guest: &Guest, at: u64, size: u64) -> Result<(u64, u64, u64), i64> {
    if (size as usize) < OPEN_HOW {
        return Err(errno::EINVAL);
    }
    /* Past a page is an extension no kernel has: E2BIG, before any read. */
    if size > 4096 {
        return Err(7); /* E2BIG */
    }
    let raw = guest.read(at, size as usize).ok_or(errno::EFAULT)?;
    /* A larger struct from a newer libc is fine while the new part is zero. */
    if raw[OPEN_HOW..].iter().any(|b| *b != 0) {
        return Err(7); /* E2BIG */
    }
    let word = |i: usize| u64::from_le_bytes(raw[i * 8..i * 8 + 8].try_into().unwrap_or([0; 8]));
    let (flags, mode, rules) = (word(0), word(1), word(2));
    if flags & !VALID != 0
        || rules & !(NO_XDEV | NO_MAGICLINKS | NO_SYMLINKS | BENEATH | IN_ROOT | CACHED) != 0
    {
        return Err(errno::EINVAL);
    }
    if mode != 0 && flags & (O_CREAT | TMPFILE) == 0 || mode & !0o7777 != 0 {
        return Err(errno::EINVAL);
    }
    /* BENEATH and IN_ROOT say opposite things of an absolute name. */
    if rules & BENEATH != 0 && rules & IN_ROOT != 0 {
        return Err(errno::EINVAL);
    }
    /* O_CREAT with O_DIRECTORY, O_TMPFILE that cannot write, the extras of O_PATH. */
    if let Some(e) = refused(flags) {
        return Err(e);
    }
    /* After every EINVAL: The EAGAIN of Linux for a create, truncate or tmpfile. */
    if rules & CACHED != 0 {
        return Err(errno::EAGAIN);
    }
    Ok((flags, mode, rules))
}
