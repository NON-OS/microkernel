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

//! MkMprotect over its range in chunks of CHUNK_PAGES pages, so the kernel
//! memory one call takes is bounded by the chunk, never by the length: a
//! range of MAX_MMAP_SIZE read whole took about 10 MiB of heap. The whole
//! range is still judged before any page changes, and each chunk is read
//! again, into the same memory, and judged again just before it changes, on the frames that read found,
//! which the change asks each leaf for (reprotect_span_in_asid). Pure, so
//! kernel_proofs runs this file as the kernel does (mprotect_rule).

/// The pages judged or changed at once: 16 MiB of range, a view of under
/// 128 KiB of words and frames.
pub(crate) const CHUNK_PAGES: u64 = 4096;

/// The chunks of a range of `pages` pages, as (first page, count), in
/// address order: each at most CHUNK_PAGES, together the range exactly.
pub(crate) fn chunks(pages: u64) -> impl Iterator<Item = (u64, u64)> {
    (0..pages.div_ceil(CHUNK_PAGES)).map(move |k| {
        let first = k * CHUNK_PAGES;
        (first, (pages - first).min(CHUNK_PAGES))
    })
}

/// Every chunk read into `view` (`read(view, first, count)`) and judged
/// (`judge`) before any changes; then each read and judged again and
/// changed (`change`) on what that read found. The view is the memory of
/// the call, taken before: a read takes none, so it cannot fail. The first
/// Err, an errno, ends the call: from the first pass nothing has changed;
/// from the second, which refuses only a page that changed under the call,
/// the chunks before it have, each on the frames it was judged on.
pub(crate) fn judge_then_change<V>(
    pages: u64,
    view: &mut V,
    mut read: impl FnMut(&mut V, u64, u64),
    mut judge: impl FnMut(&V, u64) -> Result<(), i64>,
    mut change: impl FnMut(u64, u64, &V) -> Result<(), i64>,
) -> Result<(), i64> {
    for (first, count) in chunks(pages) {
        read(view, first, count);
        judge(view, count)?;
    }
    for (first, count) in chunks(pages) {
        read(view, first, count);
        judge(view, count)?;
        change(first, count, view)?;
    }
    Ok(())
}
