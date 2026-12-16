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

//! What MkMprotect refuses, as pure rules over numbers: the call, and each
//! page as it stands. No kernel type, so the host proof crate runs this
//! file as the kernel does (userland/kernel_proofs/src/mprotect_rule).

use super::consts::{MAX_MMAP_SIZE, PAGE_SIZE, PROT_EXEC, PROT_READ, PROT_WRITE, USER_SPACE_MAX};
use super::page_bits::page_bits;

/// A refusal, by the errno Linux gives for it (mm/mprotect.c).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Refusal {
    /// EINVAL: an unaligned address, an unknown bit, write with execute, or
    /// more than one MkMmap may cover. That bound is NONOS alone: Linux
    /// answers such a length 0, or ENOMEM over a hole.
    Inval,
    /// ENOMEM: a length that wraps, or a page outside user space or unmapped.
    NoMem,
    /// EACCES: a page not the caller to change, or a change the rules of
    /// execute and of RELRO forbid.
    Acces,
}

/// A mapped page as it stands, read under the lock of its address space.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct PageNow {
    /// The leaf lets the program run the page now.
    pub(super) exec: bool,
    /// Not the caller to change: the shared clock frame, a frame a surface
    /// holds, a page of a device window, a leaf larger than 4 KiB.
    pub(super) held: bool,
    /// Inside the PT_GNU_RELRO span the loader made read only.
    pub(super) relro: bool,
}

/// The pages of a call, in the order Linux asks: an unaligned address,
/// then a length of 0 (None: the call answers 0), then a length that wraps
/// when rounded up or past the end of the address space, then the
/// protection, then the bound of MkMmap, then user space.
pub(super) fn call_pages(addr: u64, len: usize, prot: u32) -> Result<Option<(u64, u64)>, Refusal> {
    if !addr.is_multiple_of(PAGE_SIZE as u64) {
        return Err(Refusal::Inval);
    }
    if len == 0 {
        return Ok(None);
    }
    let Some(rounded) = len.checked_add(PAGE_SIZE - 1).map(|l| l & !(PAGE_SIZE - 1)) else {
        return Err(Refusal::NoMem);
    };
    let Some(end) = addr.checked_add(rounded as u64) else {
        return Err(Refusal::NoMem);
    };
    if prot_refused(prot) || rounded > MAX_MMAP_SIZE {
        return Err(Refusal::Inval);
    }
    if end > USER_SPACE_MAX + 1 {
        return Err(Refusal::NoMem);
    }
    Ok(Some((addr, (rounded / PAGE_SIZE) as u64)))
}

/// An unknown bit, or write with execute: memory a program may both write
/// and run lets it run whatever it writes (consts.rs flags_refused).
pub(super) fn prot_refused(prot: u32) -> bool {
    prot & !(PROT_READ | PROT_WRITE | PROT_EXEC) != 0
        || (prot & PROT_WRITE != 0 && prot & PROT_EXEC != 0)
}

/// What one page answers `prot` (None: it may take it). Execute is never
/// gained, so the only code a page holds is code it held when it was
/// mapped; write is never given to a page the program may run, nor to the
/// RELRO span (elf/loader/core/relro.rs).
pub(super) fn page_refusal(now: Option<PageNow>, prot: u32) -> Option<Refusal> {
    let Some(now) = now else { return Some(Refusal::NoMem) };
    let bits = page_bits(prot);
    let refused = now.held
        || (bits.exec && !now.exec)
        || (bits.write && now.exec)
        || (bits.write && now.relro);
    refused.then_some(Refusal::Acces)
}

/// The first refusal over the pages in address order, as Linux answers the
/// first range it cannot change; None when every page may take `prot`.
pub(super) fn first_refusal(
    pages: impl IntoIterator<Item = Option<PageNow>>,
    prot: u32,
) -> Option<Refusal> {
    pages.into_iter().find_map(|now| page_refusal(now, prot))
}
