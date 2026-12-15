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

//! The kernel side, read as text: every caller names the artifact it reads,
//! and the copy refuses a length before it allocates and yields between
//! pieces.

const COPY: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/copy.rs");
const LOAD: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/handle.rs");
const SPAWN: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/call.rs");
const LOCAL: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/local.rs");
const VERIFY: &str = include_str!("../../../../src/syscall/microkernel/capsule_verify/handle.rs");

#[test]
fn the_copy_refuses_first_and_yields_between_pieces() {
    let body = &COPY[COPY.find("pub(crate) fn read_blob").expect("read_blob")..];
    let refuse = body.find("if !admitted(kind, len) {").expect("the bound");
    let take = body.find("take_buffer(n)").expect("the allocation");
    assert!(refuse < take, "allocates before the bound");
    let each = &body[body.find("for (at, k) in pieces(n) {").expect("the pieces")..];
    assert!(each.contains("if at != 0 {\n            crate::sched::yield_now();\n        }"));
    assert!(each.contains("read_user_bytes(from, k)"));
}

#[test]
fn every_caller_names_its_artifact() {
    for (call, text, n) in
        [("MkCapsuleLoad", LOAD, 5), ("MkProcSpawn", SPAWN, 5), ("MkCapsuleVerify", VERIFY, 4)]
    {
        assert_eq!(text.matches("read_blob(Artifact::").count(), n, "{call}");
    }
    assert!(VERIFY.contains("read_blob(Artifact::Trailer, ptr, len)"));
    for (call, text) in [("MkCapsuleLoad", LOAD), ("MkProcSpawn", SPAWN)] {
        for kind in ["Elf", "Cert", "Manifest", "Trailer", "Args"] {
            assert!(text.contains(&format!("read_blob(Artifact::{kind}, req.")), "{call} {kind}");
        }
    }
}

#[test]
fn every_caller_holds_its_bytes_before_it_copies_and_copies_the_image_last() {
    // NKA-2026-001: a reservation across the calls in flight, taken before
    // the first copy and kept to the end of the call, with the image last.
    for (call, text) in
        [("MkCapsuleLoad", LOAD), ("MkProcSpawn", SPAWN), ("MkCapsuleVerify", VERIFY)]
    {
        let run = body(text, "fn run(");
        let held =
            run.find("let _held = hold(&[").unwrap_or_else(|| panic!("{call}: no reservation"));
        let first = run.find("read_blob(Artifact::").expect("a copy");
        assert!(held < first, "{call}: copies before it holds");
        image_last(call, run);
    }
    image_last("the cert-less forms of MkProcSpawn", body(LOCAL, "fn cert_less("));
}

fn body<'a>(text: &'a str, start: &str) -> &'a str {
    let from = text.find(start).expect("the function");
    let len = text[from..].find("\n}\n").expect("its end");
    &text[from..from + len]
}

fn image_last(call: &str, run: &str) {
    let image = run.find("read_blob(Artifact::Elf").unwrap_or_else(|| panic!("{call}: no image"));
    let last = run.rfind("read_blob(Artifact::").expect("a copy");
    assert_eq!(last, image, "{call}: a record is copied after the image");
}
