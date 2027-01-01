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

//! Which image actually runs, once `#!` has had its say.

use crate::linux::guest::Links;
use alloc::vec::Vec;

use crate::linux::abi::errno;
use crate::linux::app::{bind, AppIdentity};
use crate::linux::call::mem::map_exec::program;
use crate::linux::call::mem::map_exec_held::Held;
use crate::linux::file::visible;
use crate::linux::say::say;

use super::exec_built_in::built_in;
use super::exec_rewrite::rewrite;
use super::exec_shebang::parse;

/// The limit of Linux on how deep `#!` may point at another script.
const MAX_DEPTH: usize = 4;

pub struct Program {
    pub path: Vec<u8>,
    pub bytes: Held,
    pub argv: Vec<Vec<u8>>,
    /// The file execve named, bound to its policy: those of a script, not its
    //those of / interpreter, since the script is what was published.
    pub app: AppIdentity,
}

/// A path reached through a link is loaded, and proved, as the file it names.
pub fn resolve(links: &Links, cwd: &[u8], name: &[u8], argv: &[Vec<u8>]) -> Result<Program, u64> {
    let mut path = links.follow(visible(cwd, name), true);
    let mut args = argv.to_vec();
    let mut named: Option<AppIdentity> = None;
    for _ in 0..MAX_DEPTH {
        // The proved bytes are the mapped bytes: `bytes` is this call's own
        // pages in the personality, which no guest maps and no other thread
        // is handed; they are never written after the proof, and they are
        // what load_over maps (Program.bytes, by reference).
        let bytes = match program(&path) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return built_in(&path, args, named),
            Err(why) => return Err(unread(&path, why)),
        };
        if crate::linux::attest::verify(&path, &bytes).is_err() {
            return Err(errno::fail(errno::EPERM));
        }
        let app = match named {
            Some(app) => app,
            None => bind(&path, &bytes).map_err(|_| errno::fail(errno::EPERM))?,
        };
        named = Some(app);
        let Some(interp) = parse(&bytes) else {
            return Ok(Program { path, bytes, argv: args, app });
        };
        args = rewrite(&interp, &path, &args);
        path = links.follow(visible(cwd, &interp.path), true);
    }
    Err(errno::fail(errno::ELOOP))
}

/// ENOMEM for a program the store has and this process could not read, said
/// with the reason: answered as absent, a compiler only says that no such
/// program exists.
fn unread(path: &[u8], why: &str) -> u64 {
    let name = alloc::string::String::from_utf8_lossy(path);
    say(alloc::format!("linux: {name} does not start: {why}\n").as_bytes());
    errno::fail(errno::ENOMEM)
}
