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

//! MkMprotect on a range of the caller held under its space lock, over
//! what the call needs of the address space (Space): the paging manager in
//! the kernel (mprotect.rs), a model in kernel_proofs, which runs this
//! file as the kernel does (mprotect_rule/range_tests.rs). The rules are
//! protect_rule.rs, the chunks protect_chunks.rs.

use crate::syscall::microkernel::errnos::{ERRNO_ACCES, ERRNO_INVAL, ERRNO_NOMEM};

use super::consts::PAGE_SIZE;
use super::protect_chunks::{judge_then_change, CHUNK_PAGES};
use super::protect_rule::{first_refusal, PageNow, Refusal};

/// What MkMprotect reads and changes of the address space it holds.
pub(super) trait Space {
    /// The pages of one read, and the frame each was judged on.
    type View;
    /// Memory for reads of up to `pages` pages, taken once, before the
    /// call judges anything; None when there is none.
    fn view(&self, pages: u64) -> Option<Self::View>;
    /// `count` pages from `at` read into `view`, `between(i)` before page
    /// `i` of the read; takes no memory.
    fn read(&self, view: &mut Self::View, at: u64, count: u64, between: &dyn Fn(usize));
    /// Page `i` of a view as it stands; None when nothing maps it.
    fn page(view: &Self::View, i: usize) -> Option<PageNow>;
    /// The `count` pages from `at` changed, each only while it maps the
    /// frame of `view`, `between(i)` before page `i`; how many changed, up
    /// to the first that maps another frame.
    fn change(&self, at: u64, count: u64, view: &Self::View, between: &dyn Fn(usize)) -> usize;
    /// What the call does before page `i` of its range.
    fn between(&self, i: usize);
    /// A page was found mapping another frame than it was judged on.
    fn unchanged(&self);
}

/// The errno Linux answers a refusal with.
pub(super) fn errno(refusal: Refusal) -> i64 {
    match refusal {
        Refusal::Inval => ERRNO_INVAL,
        Refusal::NoMem => ERRNO_NOMEM,
        Refusal::Acces => ERRNO_ACCES,
    }
}

/// The `pages` pages from `start` given `prot`: the memory of the call
/// taken first, ENOMEM without it; every page judged before any changes,
/// then each chunk judged again and changed on the frames that read found.
/// A page found mapping another frame, or refused on the second read,
/// which only a page changed under the call can be, stops the call there,
/// ENOMEM as Linux answers for a page gone from the range: the pages
/// before it changed, judged, it and those after it did not.
pub(super) fn protect<S: Space>(space: &S, start: u64, pages: u64, prot: u32) -> Result<(), i64> {
    let mut view = space.view(pages.min(CHUNK_PAGES)).ok_or(ERRNO_NOMEM)?;
    let at = |first: u64| start + first * PAGE_SIZE as u64;
    let read = |view: &mut S::View, first: u64, count: u64| {
        let between = |i: usize| space.between(first as usize + i);
        space.read(view, at(first), count, &between);
    };
    let judge = |view: &S::View, count: u64| {
        let pages = (0..count as usize).map(|i| S::page(view, i));
        first_refusal(pages, prot).map_or(Ok(()), |refusal| Err(errno(refusal)))
    };
    let change = |first: u64, count: u64, view: &S::View| {
        let between = |i: usize| space.between(first as usize + i);
        if space.change(at(first), count, view, &between) != count as usize {
            space.unchanged();
            return Err(ERRNO_NOMEM);
        }
        Ok(())
    };
    judge_then_change(pages, &mut view, read, judge, change)
}
