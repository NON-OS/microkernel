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
//! What `nonos dev publish` reads of a built app: its manifest, as text and
//! as nonos dev holds it, the program, its start tag and the recipe
//! digest, the trailer, root and receipt. nonos_dev_release_check decides
//! the rest (publish_manifest, publishable): the program must be the one
//! its trailer folds to the root for, and the receipt is read as its build
//! wrote it, so one build is published again after its receipt was quoted.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{layout, Manifest};
use nonos_dev_release_check::{publish_manifest, publishable, Out, Publishable};

use crate::term::state::State;

pub(super) struct Read {
    pub manifest: Manifest,
    pub text: Vec<u8>,
    pub program: Vec<u8>,
    pub recipe: [u8; 32],
    pub tag: Vec<u8>,
    pub trailer: Vec<u8>,
    pub root: [u8; 32],
    pub receipt: Vec<u8>,
}

/// More than a receipt nonos dev build writes, which carries no quote.
const RECEIPT_MAX: u32 = 64 * 1024;

pub(super) fn read(state: &mut State, name: &str) -> Result<Read, String> {
    let file =
        |state: &mut State, rel: &str, max: u32| super::app::file(state, "publish", name, rel, max);
    let text = file(state, "app.manifest", nonos_dev::MAX_MANIFEST as u32)?;
    /* The strip shows the manifest name; the line here must name the same app. */
    let manifest = publish_manifest(name, &text)?;
    let built = (
        file(state, &layout::program(name), super::app::PROGRAM_MAX),
        file(state, &layout::recipe(name), 66),
        file(state, &layout::start_tag(name), nonos_libc::DEV_TAG_LEN as u32 + 1),
        file(state, &layout::trailer(name), 4096),
        file(state, &layout::root(name), 33),
        file(state, &layout::receipt(name), RECEIPT_MAX),
    );
    let (Ok(program), Ok(recipe), Ok(tag), Ok(trailer), Ok(root), Ok(receipt)) = built else {
        return Err(format!("nonos dev publish: {name} is not built; run nonos dev build {name}"));
    };
    /* The listing names the hash of out/NAME, and neither the quote nor the
     * keyring reads that file, so its proof is checked here first. */
    let out = Out {
        program: &program,
        recipe: &recipe,
        trailer: &trailer,
        root: &root,
        receipt: &receipt,
    };
    let Publishable { recipe, root, receipt } = publishable(name, &manifest, &out)?;
    Ok(Read { manifest, text, program, recipe, tag, trailer, root, receipt })
}
