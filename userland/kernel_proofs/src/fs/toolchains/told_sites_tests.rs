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

//! Where the toolchain path says its lines, read out of the kernel source:
//! only through `say`, which says each once; and every step answers what
//! it answered before the lines, so a line changes no errno.

use super::sites_tests::files;
use crate::proofs_8::transport_takeover::text::{between, code};

const SAY: &str = include_str!("../../../../../src/fs/toolchains/say.rs");
const LIST: &str = include_str!("../../../../../src/fs/toolchains/list.rs");
const FETCH: &str = include_str!("../../../../../src/fs/toolchains/fetch.rs");
const CALL: &str = include_str!("../../../../../src/fs/toolchains/read_call.rs");

#[test]
fn a_line_reaches_the_serial_only_through_say_once() {
    let say = between(SAY, "pub(super) fn say(", "crate::log::warn!");
    let guarded = "if first(told) { crate::sys::serial::println(line.as_bytes());";
    assert!(say.contains(&code(guarded)), "say prints without its once");
    let near: Vec<String> =
        files("serial::println").into_iter().filter(|f| f.starts_with("fs/toolchains/")).collect();
    assert_eq!(near, ["fs/toolchains/say.rs", "fs/toolchains/serve.rs"], "a line past say");
    for text in [LIST, FETCH, CALL] {
        for call in code(text).split("say(").skip(1).map(str::to_owned) {
            let slot = call.strip_prefix("ifkept{").unwrap_or(&call);
            assert!(slot.starts_with("&TOLD"), "a line said without a slot of its own: {call}");
        }
    }
}

#[test]
fn a_failed_disk_read_still_answers_eio() {
    let fetch = code(FETCH);
    let read = "read_kept(lba, step).map_err(|e| failed(placed, lba, n, e))?;";
    assert!(fetch.contains(&code(read)));
    let last = "say(&TOLD, &read_failed(placed.record.name.as_str(), lba, n, &why)); ERRNO_IO }";
    assert!(fetch.ends_with(&code(last)), "a failed read answers other than EIO");
}

#[test]
fn the_read_call_answers_as_before_the_lines() {
    let call = code(CALL);
    let ok = "Ok(bytes) if copy_to_user(buf, &bytes).is_ok() => \
              { say(&TOLD_SERVED, &answered(name, None)); done }";
    let err = "Err(e) => { match e { ERRNO_IO => say(&TOLD_FAILED, &answered(name, Some(e))), \
               ERRNO_AGAIN => say(&TOLD_BUSY, &answered(name, Some(e))), _ => {} } e }";
    assert!(call.contains(&code(ok)) && call.contains(&code(err)));
    assert!(call.contains(&code("Ok(_) => ERRNO_FAULT,")));
}

#[test]
fn the_list_holds_and_asks_again_as_before_the_lines() {
    let list = code(LIST);
    let not_yet = "Outcome::NotYet => { let kept = chosen().is_some(); \
                   say(if kept { &TOLD_READ } else { &TOLD_WAIT }, not_yet(kept)); \
                   return Err(NotYet); }";
    assert!(list.contains(&code(not_yet)), "a list not read is held");
    assert!(list.contains(&code("Outcome::NoRecords => Vec::new(),")));
    assert!(list.contains(&code("Ok(LISTED.call_once(|| found))")));
}
