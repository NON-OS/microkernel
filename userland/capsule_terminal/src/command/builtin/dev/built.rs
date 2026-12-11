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
//! What `nonos dev build` keeps when its run ends: the program it wrote, in
//! out/NAME, with this machine two tags (MkLocalSign) and the recipe
//! digest beside it (nonos_dev::layout). A run that failed, or wrote
//! something that is not a program, leaves out/ as it was; so does a tag
//! this machine does not make, both tags being made before anything is
//! written.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_dev::layout;
use nonos_libc::{mk_local_sign, mk_local_sign_len};

use crate::command::output::Output;
use crate::jobs::After;

pub(super) struct Built {
    /// The folder of the app, whole.
    pub dir: Vec<u8>,
    pub name: String,
    /// What the program is started with.
    pub required: u64,
    /// The most it may hold: what it needs and what it may ask for.
    pub ceiling: u64,
    pub recipe: [u8; 32],
}

impl After for Built {
    fn done(self: Box<Self>, owner: u32, held: Vec<u8>, status: i32, out: &mut Output<'_>) -> bool {
        let name = &self.name;
        if status != 0 {
            return fail(
                out,
                alloc::format!(
                    "{name} did not build (status {status}); the toolchain's messages are above"
                ),
            );
        }
        if !held.starts_with(b"\x7fELF") {
            return fail(out, alloc::format!("the build of {name} wrote no program"));
        }
        let (start, ceiling) = match (tag(&held, self.required), tag(&held, self.ceiling)) {
            (Ok(s), Ok(c)) => (s, c),
            (Err(e), _) | (_, Err(e)) => {
                let why = match e {
                    -1 => String::from("the Terminal holds no LocalSign on this image"),
                    e => alloc::format!("refused, {e}"),
                };
                return fail(
                    out,
                    alloc::format!("{name} was built but not tagged: {why}; out/ is as it was"),
                );
            }
        };
        let hex: String = self.recipe.iter().map(|b| alloc::format!("{b:02x}")).collect();
        let files = [
            (layout::program(name), held.as_slice()),
            (layout::start_tag(name), start.as_slice()),
            (layout::ceiling_tag(name), ceiling.as_slice()),
            (alloc::format!("{}/{name}.recipe", layout::OUT), hex.as_bytes()),
        ];
        let out_dir = [&self.dir[..], b"/", layout::OUT.as_bytes()].concat();
        if vfs::stat(owner, &out_dir).is_err() && vfs::mkdir(owner, &out_dir).is_err() {
            return fail(out, alloc::format!("{name}/{} cannot be made", layout::OUT));
        }
        for (rel, bytes) in files {
            let at = [&self.dir[..], b"/", rel.as_bytes()].concat();
            if let Err(why) = vfs::write_file(owner, &at, bytes) {
                return fail(out, alloc::format!("{name}/{rel}: {why}"));
            }
        }
        let line = alloc::format!(
            "nonos dev build: {name}/{}, {} bytes, tagged on this machine for what it needs and may ask for",
            layout::program(name),
            held.len()
        );
        out.writeln(line.as_bytes());
        true
    }
}

/// The tag of this machine over `elf` holding `caps`, or the errno refusing it.
fn tag(elf: &[u8], caps: u64) -> Result<Vec<u8>, i64> {
    let len = mk_local_sign_len(elf, caps);
    if len < 0 {
        return Err(len);
    }
    let mut buf = alloc::vec![0u8; len as usize];
    let wrote = mk_local_sign(elf, caps, &mut buf);
    if wrote < 0 {
        return Err(wrote);
    }
    buf.truncate(wrote as usize);
    Ok(buf)
}

fn fail(out: &mut Output<'_>, why: String) -> bool {
    out.writeln_error(alloc::format!("nonos dev build: {why}").as_bytes());
    false
}
