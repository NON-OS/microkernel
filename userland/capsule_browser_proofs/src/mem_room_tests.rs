// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! The browser on a machine of 256 MB with one core: a large page or
//! image is refused in words before it is built, from what the heap has
//! free and what the machine can still back, never by running out of it.

use crate::browser::mem_room::{
    image_fits, page_need, page_refused, refused_line, room, Stand, KEEP_FOR_OTHERS, PAGE_BASE,
};

const MB: u64 = 1 << 20;

/// A 256 MB machine with the desktop up: the browser's 96 MiB heap has
/// mapped 32 MiB, holds 20 MiB, and the machine has `free` MiB left.
fn small(free_mb: u64) -> Stand {
    Stand { heap_free: 12 * MB, heap_unmapped: 64 * MB, machine_free: Some(free_mb * MB) }
}

#[test]
fn the_room_is_what_the_heap_holds_and_the_machine_can_back() {
    assert_eq!(room(small(200)), 12 * MB + 64 * MB, "the heap's ceiling stops it");
    assert_eq!(room(small(40)), 12 * MB + 40 * MB - KEEP_FOR_OTHERS, "the machine stops it");
    assert_eq!(room(small(10)), 12 * MB, "nothing past what is mapped once the machine is low");
    let unsaid = Stand { machine_free: None, ..small(0) };
    assert_eq!(room(unsaid), 76 * MB, "a machine that will not say does not stop the heap");
}

#[test]
fn a_large_page_is_refused_in_words_and_a_small_one_is_built() {
    let r = room(small(48));
    assert_eq!(page_refused(300 * 1024, r), None, "an ordinary article is built");
    let why = page_refused(4 << 20, r).expect("a 4 MB page does not fit in 44 MB");
    let first = "This page is too large to show on this computer. It is 4.0 MB and needs about \
                 260.0 MB";
    assert!(why.starts_with(first), "{why}");
    assert!(why.contains("; 44.0 MB is free for it."), "{why}");
    assert!(why.ends_with("Close other tabs or programs, then reload."), "{why}");
    assert!(why.is_ascii() && !why.contains('!'), "{why}");
    /* The edge: a page needing exactly the room is built. */
    let edge = ((r - PAGE_BASE) / 64) as usize;
    assert_eq!(page_refused(edge, r), None);
    assert!(page_refused(edge + 1, r).is_some());
    assert_eq!(page_need(0), PAGE_BASE);
}

#[test]
fn an_image_whose_decode_will_not_fit_is_refused() {
    let r = room(small(30));
    assert!(image_fits(1920 * 1080 * 4, r), "a full-HD picture fits");
    assert!(!image_fits(4000 * 4000 * 4, r), "64 MB of pixels at once does not");
    assert!(image_fits(r, r) && !image_fits(r + 1, r));
}

#[test]
fn the_log_says_what_was_refused_and_the_sizes_never_the_site() {
    let line = refused_line("page", 260 * MB, 44 * MB);
    assert_eq!(line, "[BROWSER-MEM] page refused: needs 260.0 MB, 44.0 MB free\n");
    let line = refused_line("image", 256 * MB, 30 * MB);
    assert_eq!(line, "[BROWSER-MEM] image refused: needs 256.0 MB, 30.0 MB free\n");
}
