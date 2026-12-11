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

//! The label of a thread, on the rule of the kernel: text cut at a whole
//! character, control characters refused, and read only within its own
//! process, by its supervisor, or by a caller that sees every process.

#[path = "../../../src/process/core/thread_label.rs"]
mod thread_label;

use thread_label::{label_of, may_read, Refused, ThreadLabel, LABEL_LEN};

const NAME: &str = include_str!("../../../src/syscall/microkernel/process/thread_name.rs");

#[test]
fn a_short_name_is_kept_whole() {
    let l = label_of(b"worker-3").unwrap();
    assert_eq!(l.as_bytes(), b"worker-3");
    assert_eq!(label_of(b"").unwrap(), ThreadLabel::EMPTY);
}

#[test]
fn a_long_name_is_cut_at_a_whole_character() {
    assert_eq!(label_of(b"tokio-runtime-worker").unwrap().as_bytes(), b"tokio-runtime-wo");
    // Fifteen bytes and a two-byte character: the character does not fit.
    let name = "abcdefghijklmnoé".as_bytes();
    assert_eq!(label_of(name).unwrap().as_bytes(), b"abcdefghijklmno");
    for n in 0..=40 {
        let s = "ü".repeat(n);
        let got = label_of(s.as_bytes()).unwrap();
        assert!(got.as_bytes().len() <= LABEL_LEN);
        assert!(core::str::from_utf8(got.as_bytes()).is_ok(), "{n}");
    }
}

#[test]
fn a_name_read_cut_inside_a_character_reads_to_the_last_whole_one() {
    let name = "abcdefghijklmnoé".as_bytes();
    assert_eq!(label_of(&name[..16]).unwrap().as_bytes(), b"abcdefghijklmno");
}

#[test]
fn what_is_not_text_or_would_rewrite_a_line_is_refused() {
    assert_eq!(label_of(b"a\xffb"), Err(Refused::NotText));
    assert_eq!(label_of(b"a\nb"), Err(Refused::Control));
    assert_eq!(label_of(b"\x1b[2J"), Err(Refused::Control));
    assert_eq!(label_of("a\u{85}".as_bytes()), Err(Refused::Control));
}

#[test]
fn a_label_is_read_by_its_own_process_its_supervisor_or_who_sees_all() {
    for bits in 0u8..8 {
        let (group, hosts, all) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
        assert_eq!(may_read(group, hosts, all), bits != 0);
    }
}

#[test]
fn a_thread_names_only_itself() {
    let set = &NAME[NAME.find("fn set(").unwrap()..NAME.find("fn get(").unwrap()];
    assert!(set.contains("if pid != 0 && pid != u64::from(me)"));
    assert!(set.contains("return ERRNO_PERM"));
    assert!(set.contains("find_by_pid(me)"), "the label written is the caller's own");
    let get = &NAME[NAME.find("fn get(").unwrap()..];
    assert!(get.contains("if !may_read("), "a read is held to the rule");
}
