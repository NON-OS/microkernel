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

//! The size of an IPC message a program sends, under
//! src/syscall/microkernel/ipc as it ships. Each call that copies a
//! payload in refuses an empty one or one past `MAX_MESSAGE_SIZE`, 1 MiB,
//! before `copy_in` allocates for it; `copy_in` checks the range first and
//! takes the buffer fallibly, so a heap that cannot hold it is ENOMEM; and
//! the buffer a call reads its answer into is held to the same cap.

use std::path::{Path, PathBuf};

const CAP: &str = "len>crate::ipc::channel::MAX_MESSAGE_SIZE";

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/syscall/microkernel/ipc")
}

/// The code of a file, line comments dropped, white space taken out.
fn flat(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .map(|l| l.split_once("//").map_or(l, |(c, _)| c))
        .collect::<String>()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a source dir") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The body of the fn that holds `at`, from its `fn` to `at`.
fn before_in_fn(src: &str, at: usize) -> &str {
    let start = src[..at].rfind("fn").unwrap_or(0);
    &src[start..at]
}

/// The files that call `copy_in`, each with what comes before each call in
/// its fn.
fn callers() -> Vec<(String, Vec<String>)> {
    let mut files = Vec::new();
    walk(&dir(), &mut files);
    files.sort();
    files
        .iter()
        .filter_map(|f| {
            let src = flat(f);
            let before: Vec<String> = src
                .match_indices("copy_in(")
                .filter(|(i, _)| !src[..*i].ends_with("fn"))
                .map(|(i, _)| before_in_fn(&src, i).to_string())
                .collect();
            let rel = f.strip_prefix(dir()).expect("under ipc").display().to_string();
            (!before.is_empty()).then_some((rel, before))
        })
        .collect()
}

#[test]
fn the_calls_that_copy_a_payload_in_are_these() {
    let names: Vec<String> = callers().into_iter().map(|(f, _)| f).collect();
    assert_eq!(names, ["reply.rs", "reply_to.rs", "send.rs", "send_to_pid.rs"]);
}

#[test]
fn each_refuses_an_empty_or_oversized_payload_before_it_is_copied() {
    for (file, calls) in callers() {
        for before in calls {
            assert!(before.contains(CAP), "{file}: the 1 MiB cap comes before copy_in");
            assert!(before.contains("len==0"), "{file}: an empty payload is refused first");
            assert!(before.contains("returnERRNO_INVAL"), "{file}: refused EINVAL");
        }
    }
}

#[test]
fn copy_in_checks_the_range_then_takes_the_buffer_fallibly() {
    let src = flat(&dir().join("payload_in.rs"));
    let range = src.find("validate_user_read(buf,len)").expect("the range is checked");
    let take = src.find("Payload::try_zeroed(len).ok_or(ERRNO_NOMEM)?").expect("taken fallibly");
    assert!(range < take, "the range before the buffer");
    let limits = flat(&dir().join("../../../ipc/nonos_channel/limits.rs"));
    assert!(limits.contains("pubconstMAX_MESSAGE_SIZE:usize=1024*1024;"));
}

#[test]
fn the_answer_of_a_call_is_held_to_the_same_cap() {
    let src = flat(&dir().join("call/sys_ipc_call.rs"));
    let cap =
        src.find("resp_len==0||resp_len>crate::ipc::channel::MAX_MESSAGE_SIZE").expect("the cap");
    let send = src.find("send_with_correlation(").expect("the request goes through send");
    assert!(cap < send, "the answer is capped before the request goes");
}

#[test]
fn the_reader_takes_the_fn_before_a_call_and_passes_a_definition() {
    let src =
        "fnone(len:usize){iflen==0{return1;}}fntwo(buf:u64,len:usize){letd=copy_in(buf,len);}\
               fncopy_in(a:u64,b:usize){}";
    let calls: Vec<&str> = src
        .match_indices("copy_in(")
        .filter(|(i, _)| !src[..*i].ends_with("fn"))
        .map(|(i, _)| before_in_fn(src, i))
        .collect();
    assert_eq!(calls, ["fntwo(buf:u64,len:usize){letd="]);
}
