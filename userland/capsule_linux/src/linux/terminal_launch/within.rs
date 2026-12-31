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

//! `linux --in <image> <program>`: a program run inside an installed app
//! image, as the Terminal's language words name one (`make` of the gcc
//! image, `npm` of nodejs) and as a person names one they built there
//! (`./hello`). The image's closure is loaded first, so its packs and the
//! programs it keeps under the box (guest/links_box.rs) are what the
//! program finds. The image's own program is proved and its box and home
//! opened, and then the one named starts as an execve of it would
//! (call/spawn/exec_resolve.rs): a path without a leading `/` is in the
//! home, a `#!` script starts its interpreter, and a program the image has
//! not is BusyBox's own, `sh` among them. Without the image installed,
//! nothing runs and that is said.

use alloc::format;
use alloc::vec::Vec;
use core::cell::RefCell;

use super::super::launch::Launch;
use super::find::text;
use crate::linux::abi::errno;
use crate::linux::app::bind;
use crate::linux::call::spawn::exec_resolve::{resolve, Program};
use crate::linux::file::family::{choose, run_name};
use crate::linux::file::{key, store_read};
use crate::linux::guest::{Guest, Links};
use crate::linux::say::say;

struct In(RefCell<Option<Vec<u8>>>);
// SAFETY: read and set by the start of the run, before any guest exists.
unsafe impl Sync for In {}

static IN: In = In(RefCell::new(None));

/// The step a program that did not start in its image ends at, which has
/// said why (start_words.rs).
const NOT_STARTED: &[u8] = b"[LINUX] not started in its image\n";

/// The image `--in` named, kept for the launch.
pub(in crate::linux) fn name(word: &[u8]) {
    *IN.0.borrow_mut() = Some(word.to_vec());
}

/// The image `--in` named, if it did.
pub(super) fn named() -> Option<Vec<u8>> {
    IN.0.borrow().clone()
}

/// The program of the image `word`, to start `program` in with `args`;
/// None, said, when the image is not installed or its program unread.
pub(super) fn launch(word: &[u8], program: &[u8], args: Vec<Vec<u8>>, max: u32) -> Option<Launch> {
    let Some(pkg) = crate::linux::install::image_word(word) else {
        say(format!("linux: --in {}: no app image is named so\n", text(word)).as_bytes());
        return None;
    };
    let Some(name) = run_name(&pkg) else { return None };
    let pkg = choose(&name);
    let Some(own) = crate::linux::install::recorded(pkg) else {
        say(format!("linux: --in {}: {pkg} is not installed\n", text(word)).as_bytes());
        return None;
    };
    crate::linux::file::pack::run_closure(crate::linux::install::closure(pkg));
    let bytes = match store_read(&key(&own), max) {
        Ok(bytes) => bytes,
        Err(why) => {
            say(format!("linux: --in {}: {} unread: {why}\n", text(word), text(&own)).as_bytes());
            return None;
        }
    };
    // A bare name is looked for along the PATH, as a shell does; a path is
    // left as typed, for the home it may be in is not open yet.
    let first = match program.contains(&b'/') {
        true => program.to_vec(),
        false => super::super::terminal_path::find(program, Links::try_load().ok().as_ref()).0,
    };
    let mut inside = alloc::vec![first];
    inside.extend(args);
    Some(Launch { inside: Some(inside), ..Launch::store(own, bytes, Vec::new()) })
}

/// `named`, a program and its arguments, read and proved for `guest`, whose
/// box and home are those of its image, and the guest's box narrowed to it.
/// A script runs under the policy of its interpreter, never wider than the
/// box of the image.
pub(in crate::linux) fn step_in(
    guest: &mut Guest,
    named: &[Vec<u8>],
) -> Result<Program, &'static [u8]> {
    let first = named.first().map_or(&b""[..], |n| &n[..]);
    let program = resolve(&guest.links, &guest.cwd, first, named).map_err(|e| {
        let why = match e {
            e if e == errno::fail(errno::ENOENT) => "no such program in the image or in its home",
            e if e == errno::fail(errno::EPERM) => "nothing vouches for it on this machine",
            e if e == errno::fail(errno::ELOOP) => "its scripts name each other without end",
            _ => "it could not be read",
        };
        say(format!("linux: {} does not start: {why}\n", text(first)).as_bytes());
        NOT_STARTED
    })?;
    let app = match program.argv.len() == named.len() {
        true => program.app,
        false => bind(&program.path, &program.bytes).map_err(|why| {
            say(format!("linux: {} does not start: {why}\n", text(first)).as_bytes());
            NOT_STARTED
        })?,
    };
    guest.app = guest.app.exec(&crate::linux::boxed::exec_program(app));
    Ok(program)
}
