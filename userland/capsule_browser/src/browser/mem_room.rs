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

//! How much memory the browser can still take, and whether a page or an
//! image fits in it, so either is refused in words before it is built
//! rather than the heap running out halfway through. On a machine of
//! 256 MB the heap's own ceiling is rarely what stops it: what the rest
//! of the system has left is.

use alloc::format;
use alloc::string::String;

use crate::browser::dom::node::NodeKind;
use crate::browser::dom::Dom;

/// Left for every other program when the browser counts what it can grow
/// into: the system runs on, whatever a page asks.
pub const KEEP_FOR_OTHERS: u64 = 16 << 20;

/// What building a page takes, for each byte of its text: the DOM, the
/// styles, the boxes and the display list together. A 695 KB article of
/// 11,236 nodes peaks at 41 MiB, about 60 times its size.
pub const PAGE_PER_BYTE: u64 = 64;
/// What building any page takes besides, whatever its size.
pub const PAGE_BASE: u64 = 4 << 20;

/// What laying out a parsed page takes, for each element: its styles.
pub const PER_ELEMENT: u64 = 600;
/// For each element that gets a box, up to the most boxes a page gets
/// (`BOXES`): the box and the fragments it paints.
pub const PER_BOX: u64 = 6_000;
/// The most boxes a page is laid out with (layout collect.rs `MAX_BOXES`).
pub const BOXES: usize = 20_000;
/// For each word of its text: the fragment it is laid out as.
pub const PER_WORD: u64 = 800;

/// The heap and the machine as they stand, in bytes.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    /// Mapped by the heap and not in use.
    pub heap_free: u64,
    /// The heap's ceiling less what it has mapped: room it may grow into.
    pub heap_unmapped: u64,
    /// Free on the machine, or None when the kernel would not say.
    pub machine_free: Option<u64>,
}

/// The bytes the browser can still take: what its heap holds free, and as
/// much of the rest of its ceiling as the machine can back, less
/// `KEEP_FOR_OTHERS`.
pub fn room(s: Stand) -> u64 {
    let backed = match s.machine_free {
        Some(free) => s.heap_unmapped.min(free.saturating_sub(KEEP_FOR_OTHERS)),
        None => s.heap_unmapped,
    };
    s.heap_free.saturating_add(backed)
}

/// What building a page of `bytes` of text takes.
pub fn page_need(bytes: usize) -> u64 {
    (bytes as u64).saturating_mul(PAGE_PER_BYTE).saturating_add(PAGE_BASE)
}

/// Why a page of `bytes` is not built with `room` bytes to build it in, in
/// the words its error page gives, or None when it fits.
pub fn page_refused(bytes: usize, room: u64) -> Option<String> {
    refused(bytes, page_need(bytes), room)
}

/// What laying out a parsed page of `elements` and `words` takes, its DOM
/// aside: never short of what the pages the proofs measure took at their
/// peak (page_memory.rs), whatever their shape.
pub fn layout_need(elements: usize, words: usize) -> u64 {
    let boxed = elements.min(BOXES) as u64;
    PAGE_BASE
        .saturating_add((elements as u64).saturating_mul(PER_ELEMENT))
        .saturating_add(boxed.saturating_mul(PER_BOX))
        .saturating_add((words as u64).saturating_mul(PER_WORD))
}

/// The elements and the words of the text laid out of `dom`: a script's
/// or a style sheet's text is not laid out.
pub fn counts(dom: &Dom) -> (usize, usize) {
    let (mut elements, mut words) = (0, 0);
    for n in &dom.nodes {
        match n.kind {
            NodeKind::Element => elements += 1,
            NodeKind::Text => {
                let tag = dom.nodes.get(n.parent).map_or("", |p| p.tag.as_str());
                if tag != "script" && tag != "style" {
                    words += n.text.split_ascii_whitespace().count();
                }
            }
            _ => {}
        }
    }
    (elements, words)
}

/// What a page too large for the memory left says first.
pub const TOO_LARGE: &str = "This page is too large to show on this computer.";

/// Why a page of `bytes` that takes `need` to show is not built with
/// `room` bytes free, in the words its error page gives.
pub fn refused(bytes: usize, need: u64, room: u64) -> Option<String> {
    (need > room).then(|| {
        format!(
            "{TOO_LARGE} It is {} and needs about {} of memory to show; {} is free for it. \
             Close other tabs or programs, then reload.",
            mb(bytes as u64),
            mb(need),
            mb(room)
        )
    })
}

/// The line the log gives a refusal of `what` ("page" or "image") that
/// needed `need` bytes with `room` free: sizes only, never the site.
pub fn refused_line(what: &str, need: u64, room: u64) -> String {
    format!("[BROWSER-MEM] {what} refused: needs {}, {} free\n", mb(need), mb(room))
}

/// Whether an image whose decode holds `bytes` at once fits in `room`.
pub fn image_fits(bytes: u64, room: u64) -> bool {
    bytes <= room
}

/// The room the browser has now, from the heap's figures and the
/// machine's.
#[cfg(not(feature = "harness"))]
pub fn room_now() -> u64 {
    let h = nonos_libc::heap_stats();
    let heap_free = h.mapped.saturating_sub(h.used) as u64;
    let heap_unmapped = h.size.saturating_sub(h.mapped) as u64;
    let machine_free = nonos_libc::mem_kb().map(|(_, free)| free.saturating_mul(1024));
    room(Stand { heap_free, heap_unmapped, machine_free })
}

/// Why a page of `bytes` of text is not built with the room the browser has
/// now, said in the log by its sizes, or None when it fits.
#[cfg(not(feature = "harness"))]
pub fn text_refused(bytes: usize) -> Option<String> {
    let room = room_now();
    let why = page_refused(bytes, room)?;
    nonos_libc::slice::bytes::debug_line(refused_line("page", page_need(bytes), room).as_bytes());
    Some(why)
}

/// Why the parsed page `dom` of `bytes` is not laid out with the room the
/// browser has now, said in the log by its sizes, or None when it fits.
#[cfg(not(feature = "harness"))]
pub fn layout_refused(dom: &Dom, bytes: usize) -> Option<String> {
    let (elements, words) = counts(dom);
    let (need, room) = (layout_need(elements, words), room_now());
    let why = refused(bytes, need, room)?;
    nonos_libc::slice::bytes::debug_line(refused_line("page", need, room).as_bytes());
    Some(why)
}

/* A size in MB with a tenth, as the error page gives it. */
fn mb(n: u64) -> String {
    let tenths = n.saturating_mul(10) / (1 << 20);
    format!("{}.{} MB", tenths / 10, tenths % 10)
}
