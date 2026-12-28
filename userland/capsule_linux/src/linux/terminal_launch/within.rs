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

//! `linux --in <image> <program>`: a program of an installed app image run
//! inside that image, as the Terminal's language words name one (`make` of
//! the gcc image, `npm` of nodejs). The image's closure is loaded first, so
//! its packs and the programs it keeps under the box (guest/links_box.rs)
//! are what the program finds; the program starts as the image's own
//! program would exec it, inside the listing's box and its home
//! (start_guest.rs); and a `#!` script starts its interpreter with the
//! script as its first argument, as an execve of it would. Without the
//! image installed, nothing runs and that is said.

use alloc::format;
use alloc::vec::Vec;
use core::cell::RefCell;

use super::super::launch::Launch;
use super::find::text;
use crate::linux::file::family::{choose, run_name};
use crate::linux::file::{key, store_read};
use crate::linux::guest::Links;
use crate::linux::say::say;

struct In(RefCell<Option<Vec<u8>>>);
// SAFETY: read and set by the start of the run, before any guest exists.
unsafe impl Sync for In {}

static IN: In = In(RefCell::new(None));

/// The image `--in` named, kept for the launch.
pub(in crate::linux) fn name(word: &[u8]) {
    *IN.0.borrow_mut() = Some(word.to_vec());
}

/// The image `--in` named, if it did.
pub(super) fn named() -> Option<Vec<u8>> {
    IN.0.borrow().clone()
}

/// `program` of the image `word`, with `args`; None, said, when the image
/// is not installed or the program cannot be read.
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
    let links = Links::try_load().ok();
    let (named, path) = super::super::terminal_path::find(program, links.as_ref());
    let read = |path: &[u8]| match store_read(&key(path), max) {
        Ok(bytes) => Some(bytes),
        Err(why) => {
            say(format!("linux: --in {}: {} unread: {why}\n", text(word), text(path)).as_bytes());
            None
        }
    };
    let bytes = read(&path)?;
    let (path, bytes, args, argv0) = match crate::linux::call::spawn::exec_shebang::parse(&bytes) {
        Some(interp) => {
            let at = match &links {
                Some(l) => l.follow(interp.path, true),
                None => interp.path,
            };
            let mut words: Vec<Vec<u8>> = interp.arg.into_iter().collect();
            words.push(named);
            words.extend(args);
            (at.clone(), read(&at)?, words, None)
        }
        None => (path.clone(), bytes, args, (path != named).then_some(named)),
    };
    let under = read(&own)?;
    Some(Launch { argv0, under: Some((own, under)), ..Launch::store(path, bytes, args) })
}
