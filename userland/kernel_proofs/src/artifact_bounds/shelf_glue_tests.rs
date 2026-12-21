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

//! The kernel side of the shelf, read as text: the copy keeps its blob on
//! the shelf at every yield, each caller takes its copies off only after
//! the last copy that can yield, and the teardown of a thread frees what
//! it kept.

const COPY: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/copy.rs");
const LOAD: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/handle.rs");
const SPAWN: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/call.rs");
const LOCAL: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/local.rs");
const AGAIN: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/copy.rs");
const TOOL: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/tool.rs");
const NAMED: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/named.rs");
const VERIFY: &str = include_str!("../../../../src/syscall/microkernel/capsule_verify/handle.rs");
const FORGET: &str = include_str!("../../../../src/process/exit/forget.rs");

fn body<'a>(text: &'a str, start: &str) -> &'a str {
    let from = text.find(start).expect("the function");
    let len = text[from..].find("\n}\n").expect("its end");
    &text[from..from + len]
}

#[test]
fn the_copy_has_its_blob_out_only_between_two_yields() {
    let run = body(COPY, "pub(crate) fn read_blob");
    let keep = run.find("let kept = Copied::keep(blob)?;").expect("kept before the pieces");
    let each = run.find("for (at, k) in pieces(n) {").expect("the pieces");
    assert!(keep < each);
    let lend = run.find("let mut blob = kept.lend()?;").expect("out for a piece");
    let back = run.find("kept.put_back(blob)?;").expect("back before the yield");
    let read = run.find("read_user_bytes(from, k)").expect("the piece");
    assert!(read < lend && lend < back, "out only to add the piece read");
    assert!(!run[lend..back].contains("yield"), "a yield with the blob out");
    assert_eq!(run.matches("lend()").count(), 1);
}

#[test]
fn every_caller_takes_its_copies_only_after_its_last_yield() {
    let tool = body(TOOL, "pub(super) fn start(req: &ProcSpawnRequest, stdio");
    let bodies = [
        ("MkCapsuleLoad", body(LOAD, "fn run(")),
        ("MkProcSpawn", body(SPAWN, "fn run(")),
        ("the cert-less forms", body(LOCAL, "fn cert_less(")),
        ("the copy form", body(AGAIN, "pub(super) fn copy(")),
        ("the tool form", tool),
        ("MkCapsuleVerify", body(VERIFY, "fn run(")),
    ];
    // The one take before the image: the root of step 1, whose strings go
    // back on the shelf before the next yield (below).
    let root = "let read_root = || read_blob(Artifact::Manifest, ptr, len)?.take();";
    for (call, run) in bodies {
        let last = run.rfind("read_blob(Artifact::Elf").unwrap_or_else(|| panic!("{call}"));
        for line in run.lines().filter(|l| l.contains(".take()") && !l.contains(root)) {
            let at = run.find(line).expect("the line");
            assert!(at > last, "{call}: taken before the image is copied: {line}");
        }
    }
    let step = tool.find("tool_step_one(caller, asked, len, read_root)?;").expect("step 1");
    let image = tool.find("read_blob(Artifact::Elf").expect("the image");
    for kept in ["Copied::keep(first.run.into_bytes())?", "Copied::keep(first.root.into_bytes())?"]
    {
        let at = tool.find(kept).unwrap_or_else(|| panic!("{kept}"));
        assert!(step < at && at < image, "{kept}: not on the shelf across the image");
    }
    let named = body(NAMED, "pub(super) fn start(req: &ProcSpawnRequest, _: NamedForm)");
    let both = named.find("let (name, root) = (name.take()?, root.take()?);").expect("taken");
    assert!(named.rfind("read_blob(Artifact::Elf").is_some_and(|at| at < both));
}

#[test]
fn a_root_that_is_no_text_is_refused_where_it_was_copied() {
    let run = body(LOCAL, "fn cert_less(");
    let root = run.find("read_blob(Artifact::Manifest").expect("the root");
    let text = run.find("root.holds(|r| core::str::from_utf8(r).is_ok())?").expect("read in place");
    let trailer = run.find("read_blob(Artifact::Trailer").expect("the trailer");
    assert!(root < text && text < trailer, "a root that is no text costs the image copy");
}

#[test]
fn the_teardown_of_a_thread_frees_its_copies() {
    let body = body(FORGET, "pub(super) fn forget(");
    let reserved = body.find("capsule_load::give_back(pid);").expect("the bytes");
    let copies = body.find("capsule_load::forget_copies(pid);").expect("the copies");
    assert!(reserved < copies);
}
