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

//! A stdout or stderr write the kernel heap cannot hold is refused with
//! ENOMEM and counted, never reported done while dropped, and the count is
//! said in plain words built without the heap (stdout_deliver.rs,
//! stdout_refused.rs).

use crate::proofs::proofs_4::ipc_wipe::message::IpcMessage;
use crate::proofs::proofs_4::ipc_wipe::watch::{allocs_during, with_heap_left};
use crate::stdout_refused::{said_at, words, WORDS_MAX};

const DELIVER: &str = include_str!("../../../src/syscall/microkernel/stdout_deliver.rs");
const WRITE: &str = include_str!("../../../src/syscall/microkernel/stdout_write.rs");

/// The body of `fn name` in `src`, to its closing brace at the margin.
fn body<'a>(src: &'a str, name: &str) -> &'a str {
    let at = src.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("no fn {name}"));
    let end = at + src[at..].find("\n}\n").expect("its end");
    &src[at..end]
}

fn said(n: u64) -> String {
    let mut out = [0u8; WORDS_MAX];
    let len = words(n, &mut out);
    String::from_utf8(out[..len].to_vec()).expect("plain words")
}

#[test]
fn the_first_refusal_and_each_power_of_ten_are_said() {
    let at: Vec<u64> = (0..=100_000).filter(|&n| said_at(n)).collect();
    assert_eq!(at, [1, 10, 100, 1_000, 10_000, 100_000]);
    for n in [2, 9, 11, 20, 99, 101, 110, 1_001, u64::MAX] {
        assert!(!said_at(n), "{n} is not said");
    }
    assert!(said_at(10_000_000_000_000_000_000));
}

#[test]
fn the_words_carry_the_count_and_what_the_writer_was_told() {
    assert_eq!(
        said(1),
        "stdout: 1 program writes refused so far: the kernel heap could not hold them, \
         and each writer was told ENOMEM to write again"
    );
    assert!(said(1_000).starts_with("stdout: 1000 program writes refused so far: "));
    let most = said(u64::MAX);
    assert!(most.contains("18446744073709551615 program writes refused"));
    assert!(most.ends_with("told ENOMEM to write again"), "the words are whole: {most}");
    assert!(most.len() <= WORDS_MAX);
}

#[test]
fn the_words_take_nothing_from_the_heap() {
    let mut out = [0u8; WORDS_MAX];
    let (allocs, len) = allocs_during(|| words(12_345, &mut out));
    assert_eq!(allocs, 0);
    assert!(len > 0);
    let (allocs, _) = allocs_during(|| said_at(10_000));
    assert_eq!(allocs, 0);
}

// The message of a write is what the heap may refuse: with none left it
// cannot be built, which is the arm the write answers ENOMEM.
#[test]
fn at_low_memory_the_message_of_a_write_cannot_be_built() {
    let bytes = [0x41u8; 256];
    for left in [0, 1, 16, 64] {
        let built =
            with_heap_left(left, || IpcMessage::new("stdout.7", "stdout.7", &bytes).is_ok());
        assert!(!built, "built with {left} bytes left");
    }
    assert!(IpcMessage::new("stdout.7", "stdout.7", &bytes).is_ok(), "with the heap, it builds");
}

#[test]
fn a_write_whose_message_cannot_be_built_is_refused_not_reported_done() {
    let into = body(DELIVER, "into_inbox");
    let arm = &into[into.find("IpcMessage::new(name, name, bytes)").expect("the build")..];
    let refusal = &arm[arm.find("Err(_) =>").expect("the failed build")..];
    let refusal = &refusal[..refusal.find(',').expect("its end")];
    assert_eq!(refusal.trim(), "Err(_) => refused()");
    // What reaches serial is only what was taken or dropped by its route.
    assert!(into.contains("if rc == done {\n        to_serial(writer, pid, bytes);"));
}

#[test]
fn a_refusal_answers_enomem_counts_and_says_it_without_the_heap() {
    let refused = body(DELIVER, "refused");
    assert!(refused.contains("REFUSED.fetch_add(1, Ordering::Relaxed)"));
    assert!(refused.contains("if said_at(n) {"));
    assert!(refused.contains("let len = words(n, &mut out);"));
    assert!(refused.contains("crate::log::log(crate::log::Severity::Warn, text)"));
    assert!(refused.trim_end().ends_with("ERRNO_NOMEM"));
    for heap in ["format!", "info!", "warn!", "String", "Vec", "alloc::"] {
        assert!(!refused.contains(heap), "the refusal uses the heap: {heap}");
    }
}

#[test]
fn a_write_is_far_inside_a_message() {
    assert!(WRITE.contains("const MAX_LEN: usize = 256;"));
    const { assert!(256 <= crate::proofs::proofs_4::ipc_wipe::limits::MAX_MESSAGE_SIZE) };
}
