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

//! The bytes of a library mapped to run, read into pages of their own a
//! window at a time (map_exec_windows.rs, map_exec_held.rs): every byte in
//! its place, a cut or long read refused, and the refusal said in words.

use crate::calls::map_exec_windows::fill_windows;

fn file(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 7 + i / 251) as u8).collect()
}

fn reader(src: &[u8]) -> impl FnMut(u64, u32) -> Result<Vec<u8>, &'static str> + '_ {
    |off, len| Ok(src[off as usize..(off as usize + len as usize).min(src.len())].to_vec())
}

#[test]
fn every_byte_lands_where_it_was_in_the_file() {
    for (n, window) in [(0, 4), (1, 4), (4, 4), (5, 4), (4097, 1000), (10_000, 1 << 20)] {
        let src = file(n);
        let mut into = vec![0xAAu8; n];
        fill_windows(&mut into, window, reader(&src)).unwrap();
        assert_eq!(into, src, "{n} bytes, windows of {window}");
    }
}

#[test]
fn each_read_asks_at_most_a_window_from_where_the_last_ended() {
    let src = file(10);
    let mut asked = Vec::new();
    let mut into = [0u8; 10];
    fill_windows(&mut into, 4, |off, len| {
        asked.push((off, len));
        Ok(src[off as usize..][..len as usize].to_vec())
    })
    .unwrap();
    assert_eq!(asked, [(0, 4), (4, 4), (8, 2)]);
}

#[test]
fn a_cut_or_long_read_is_refused_and_a_failed_one_said() {
    let src = file(9);
    let mut into = [0u8; 9];
    let cut =
        fill_windows(&mut into, 4, |off, len| Ok(src[off as usize..][..len as usize - 1].to_vec()));
    assert_eq!(cut, Err("the file read back another length than it had"));
    let long = fill_windows(&mut into, 4, |_, len| Ok(vec![0; len as usize + 1]));
    assert!(long.is_err());
    assert_eq!(fill_windows(&mut into, 4, |_, _| Err("vfs read failed")), Err("vfs read failed"));
}

const HELD: &str = include_str!("../../../capsule_linux/src/linux/call/mem/map_exec_held.rs");
const EXEC: &str = include_str!("../../../capsule_linux/src/linux/call/mem/map_exec.rs");
const FILE: &str = include_str!("../../../capsule_linux/src/linux/call/mem/map_file.rs");

/// Fresh pages of this process, filled before they are handed out, and
/// given back when the bytes are dropped; no guest memory is ever read.
#[test]
fn the_held_bytes_are_fresh_pages_filled_then_given_and_unmapped() {
    let body = &HELD[HELD.find("pub fn read_held(").unwrap()..];
    let fresh = body.find("mmap_fresh(span, PROT_READ_WRITE)").expect("fresh pages");
    let fill = body.find("fill_windows(into, WINDOW, read)?;").expect("filled");
    let given = body.find("Ok(held)").expect("given");
    assert!(fresh < fill && fill < given);
    assert!(HELD.contains("let _ = mk_munmap(at, len.max(1).next_multiple_of(PAGE));"));
    assert!(!HELD.contains("guest.") && !HELD.contains("Guest"), "never the memory of a guest");
}

/// A refusal is still EPERM, and it now says the file and why, a bounded
/// number of times a run.
#[test]
fn a_refused_exec_mapping_says_the_file_and_why() {
    assert!(FILE.contains(
        "if let Some(Err(why)) = &proved {\n        return refused(guest, req.fd, why);"
    ));
    let body = &EXEC[EXEC.find("pub fn refused(").unwrap()..];
    let said = body.find("crate::linux::start::say(line.as_bytes());").unwrap();
    let bound = body.find("if SAID.fetch_add(1, Relaxed) < SAY_MOST {").unwrap();
    let eperm = body.find("errno::fail(errno::EPERM)").unwrap();
    assert!(bound < said && said < eperm);
    assert!(body.contains("is not mapped to run: {why}"));
}

/// A library read from the store, not the descriptor, goes to pages of its
/// own too whenever the store says its size; only a file it cannot size is
/// read whole into the heap.
#[test]
fn the_store_fallback_reads_into_pages_of_its_own() {
    let body = &EXEC[EXEC.find("fn from_store(").unwrap()..];
    let sized = body.find("Ok((size, _)) if size <= u64::from(MAX_IMAGE) => {").unwrap();
    let held = body.find("read_held(size, |offset, len| stream.read_window(offset, len))").unwrap();
    let heap = body.find("_ => Ok(Held::Heap(store_read(&k, MAX_IMAGE)?)),").unwrap();
    assert!(sized < held && held < heap);
}

const RESOLVE: &str = include_str!("../../../capsule_linux/src/linux/call/spawn/exec_resolve.rs");

/// A program for an exec takes the same way: cc1 is 42 MB, and one
/// allocation of that found no room beside what a build keeps in the heap.
/// A program that is there and did not read is never answered as absent.
#[test]
fn an_exec_reads_its_program_into_pages_of_its_own_and_says_why_it_did_not() {
    let body = &EXEC[EXEC.find("fn program(").unwrap()..EXEC.find("const SAY_MOST").unwrap()];
    assert!(body.contains("Ok((_, false)) => from_store(at).map(Some),"));
    assert!(!body.contains("store_read("), "never into the heap");
    let read = RESOLVE.find("let bytes = match program(&path) {").unwrap();
    let absent = RESOLVE.find("Ok(None) => return built_in(&path, args, named),").unwrap();
    let unread = RESOLVE.find("Err(why) => return Err(unread(&path, why)),").unwrap();
    assert!(read < absent && absent < unread && !RESOLVE.contains("store_read"));
    let said = &RESOLVE[RESOLVE.find("fn unread(").unwrap()..];
    assert!(said.contains("does not start: {why}") && said.contains("errno::fail(errno::ENOMEM)"));
}

/// The pages are the guest's to write only when nothing will run them: a
/// thread of the guest beside the call finds them read-only while they fill.
#[test]
fn pages_to_be_run_are_filled_while_the_guest_cannot_write_them() {
    let map = FILE.find("guest.map(at, span, proved.is_none(), false)").expect("read-only");
    let fill = FILE.find("fill_from(guest, &bytes, req, at)").expect("filled");
    assert!(map < fill && !FILE.contains("guest.map(at, span, true"));
}
