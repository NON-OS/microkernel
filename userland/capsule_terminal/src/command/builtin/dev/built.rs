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
//! out/NAME, with the trailer and developer root that prove it on another
//! machine (nonos_dev_root), the receipt of the build (nonos_dev::receipt),
//! the two tags of this machine (MkLocalSign) and the recipe digest beside
//! it (nonos_dev::layout). Whether anything is kept
//! is for nonos_dev::judge: a failed run, no program, or a tag refused (a release
//! terminal holds no LocalSign) keeps nothing, out/ left as it was.

use alloc::{boxed::Box, string::String, vec::Vec};

use nonos_dev::{judge, layout, receipt, Made};

use super::out::tag;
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
    /// The tree hash of the sources the build was given.
    pub tree: [u8; 32],
}

impl After for Built {
    fn done(self: Box<Self>, owner: u32, held: Vec<u8>, status: i32, out: &mut Output<'_>) -> bool {
        let name = &self.name;
        let mut ask = |caps: u64| tag(&held, caps);
        let (start, ceiling) = match judge(status, &held, &mut ask, self.required, self.ceiling) {
            Ok(tags) => tags,
            Err(why) => return fail(out, why.says(name)),
        };
        let Some(proof) = nonos_dev_root::app_proof_of(&held, self.required) else {
            return fail(out, alloc::format!("{name}: no trailer folds for this program"));
        };
        let made =
            Made { program: &held, tree: self.tree, recipe: self.recipe, trailer: &proof.trailer };
        let Some(receipt) = receipt(&made) else {
            return fail(out, alloc::format!("{name}: no receipt is written for this build"));
        };
        let hex: String = self.recipe.iter().map(|b| alloc::format!("{b:02x}")).collect();
        let files = [
            (layout::program(name), held.as_slice()),
            (layout::start_tag(name), start.as_slice()),
            (layout::ceiling_tag(name), ceiling.as_slice()),
            (alloc::format!("{}/{name}.recipe", layout::OUT), hex.as_bytes()),
            (layout::trailer(name), proof.trailer.as_slice()),
            (layout::root(name), proof.root.as_slice()),
            (layout::receipt(name), receipt.as_slice()),
        ];
        if let Err(why) = super::out::write(owner, &self.dir, name, &files) {
            return fail(out, why);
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

fn fail(out: &mut Output<'_>, why: String) -> bool {
    out.writeln_error(alloc::format!("nonos dev build: {why}").as_bytes());
    false
}
