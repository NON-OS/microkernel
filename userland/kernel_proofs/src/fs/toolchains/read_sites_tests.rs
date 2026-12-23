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

//! What `MkToolchainRead` asks before it reads or answers, read out of the
//! kernel source: the reader before the list, the range before the buffer,
//! the whole buffer before the copy; the disk read never under the lock;
//! the kept disk alone; a chunk put only by the shelf.

use super::sites_tests::files;
use crate::proofs_8::transport_takeover::text::{between, code};

const CALL: &str = include_str!("../../../../../src/fs/toolchains/read_call.rs");
const SERVE: &str = include_str!("../../../../../src/fs/toolchains/serve.rs");
const FETCH: &str = include_str!("../../../../../src/fs/toolchains/fetch.rs");
const CACHE: &str = include_str!("../../../../../src/fs/toolchains/cache.rs");

fn order(text: &str, steps: &[&str]) {
    let c = code(text);
    let at = |s: &str| c.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    for w in steps.windows(2) {
        assert!(at(w[0]) < at(w[1]), "{} is not before {}", w[0], w[1]);
    }
}

#[test]
fn the_call_asks_the_reader_the_range_and_the_buffer_before_it_answers() {
    order(
        CALL,
        &[
            "if !reader(crate::hardware::broker::holder_of(pid)) { return ERRNO_PERM; }",
            "let Ok(bundles) = listed() else",
            "let want = range(placed.record.body_len, offset, len);",
            "if validate_user_write(buf, n).is_err() { return ERRNO_FAULT; }",
            "match answer((bundles.len(), pid), (i, placed), &want, n)",
            "copy_to_user(buf, &bytes)",
        ],
    );
}

#[test]
fn shootdowns_are_served_between_chunks_and_between_disk_steps() {
    let each = between(CALL, "for c in chunks(want) {", "Ok(out)");
    assert!(each.starts_with(&code("for c in chunks(want) { crate::smp::serve_shootdowns();")));
    let step = between(FETCH, "while done < at.sectors {", "done += n;");
    assert!(step.starts_with(&code("while done < at.sectors { crate::smp::serve_shootdowns();")));
}

#[test]
fn no_disk_read_runs_under_the_shelf_lock() {
    let serve = code(SERVE);
    for statement in serve.split([';', '}']) {
        let locked = statement.contains(".lock()");
        assert!(!(locked && statement.contains("fetch(")), "a read under the lock: {statement}");
        assert!(!(locked && statement.contains("Checked::of(")), "a hash under the lock");
    }
    assert_eq!(serve.matches("fetch(").count(), 2, "a read the pin does not know");
    assert!(!serve.contains("=shelf.lock()"), "a guard held past its statement");
    let after: Vec<&str> = serve.split(".lock()").skip(1).collect();
    assert_eq!(after.len(), 3, "a lock the pin does not know");
    assert!(after.iter().all(|a| a.starts_with('.')), "a guard bound to a name");
}

#[test]
fn the_read_takes_the_kept_disk_alone_and_checks_what_it_answers() {
    let fetch = code(FETCH);
    assert!(fetch.contains(&code(
        "use crate::hardware::block_device::{read_kept, tools, BlockDeviceError};"
    )));
    assert!(!fetch.contains("selected") && !fetch.contains("chosen"));
    let serve = code(SERVE);
    let check =
        "let checked = Checked::of(read, |bytes| r.check_chunk(hashes, p.chunk, bytes).is_ok());";
    assert!(serve.contains(&code(check)), "the chunk is not checked before the lock");
    assert!(serve.contains(&code("match shelf.lock().settle(i, p.chunk, checked) {")));
    assert!(serve.contains(&code("r.check_hashes(&read).is_ok().then(|| Arc::new(read))")));
    assert!(code(CACHE).contains(&code("pub(super) fn put(")), "the cache is put from outside");
    let near: Vec<String> =
        files(".put(").into_iter().filter(|f| f.starts_with("fs/toolchains/")).collect();
    assert_eq!(near, ["fs/toolchains/shelf.rs"], "a chunk put past the check");
}

#[test]
fn a_refusal_is_ebadmsg_a_second_reader_eagain_and_a_failed_read_gives_back() {
    let serve = code(SERVE);
    for arm in [
        "Look::Refused => return Err(ERRNO_BADMSG),",
        "Look::Reading(_) => return Err(ERRNO_AGAIN),",
        "Found::Refused => return Err(ERRNO_BADMSG),",
        "let read = fetch(placed, &run).map_err(|e| release(shelf, i, caller, e))?;",
    ] {
        assert!(serve.contains(&code(arm)), "no `{arm}`");
    }
    let last = code("crate::log::warn!(\"{}\", line); } ERRNO_BADMSG }");
    assert!(serve.ends_with(&last), "a refusal answers as a read that failed");
    let claim = serve.find(&code("match claim(shelf, i, caller) {")).expect("a claim");
    assert!(claim > serve.find(&code("let run = at..")).expect("the run first"));
}
