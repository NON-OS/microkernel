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

//! What `nonos dev prove` says of a built app, from the bytes of its
//! folder: what its files prove and what they do not. The trailer is
//! checked as publish and an importing machine check it (fold.rs), and the
//! receipt must name this program, this recipe and this trailer. The fold
//! is a hash path read in the clear, so the line says so and claims no
//! zero-knowledge proof.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{manifest_line, misnamed, parse, recipe_of};
use nonos_hash::sha256;
use nonos_receipt::Receipt;

use crate::{proves, Out, EPOCH};

fn short(d: &[u8; 32]) -> String {
    d[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// The lines for the build of `name`, or the one line that says why not.
pub fn proven(name: &str, text: &[u8], out: &Out<'_>) -> Result<Vec<String>, String> {
    let m = parse(text).map_err(|r| manifest_line("prove", name, r))?;
    if m.name != name {
        return Err(misnamed("prove", name, &m.name));
    }
    let again = |file: &str| {
        format!("nonos dev prove: {name}/out/{name}.{file} does not read; build it again")
    };
    let recipe = recipe_of(out.recipe).ok_or_else(|| again("recipe"))?;
    let receipt = Receipt::decode(out.receipt).map_err(|_| again("receipt"))?;
    let root = <[u8; 32]>::try_from(out.root).map_err(|_| again("root"))?;
    let program = *blake3::hash(out.program).as_bytes();
    let not =
        |what: &str| format!("nonos dev prove: {name}/out/{name} is not {what}; build it again");
    if proves(out.program, m.required, &root, out.trailer).is_err() {
        return Err(not("the program its trailer proves"));
    }
    let b = &receipt.build;
    let trailer = receipt.admission.event_body[32..64] == sha256(out.trailer)[..];
    if b.elf_digest != program || b.recipe_digest != recipe || !trailer {
        return Err(not("the program, recipe and trailer its receipt names"));
    }
    let caps = m.required.count_ones();
    let quoted = !receipt.quote.document.is_empty();
    Ok(alloc::vec![
        format!("{name}: proven: its trailer folds to the developer root {} for this program ({}) with exactly the {caps} capabilities its manifest needs, at policy epoch {EPOCH}", short(&root), short(&program)),
        "the fold is a hash path checked in the clear, as the kernel checks it at start and another machine at import; it is not a zero-knowledge proof".into(),
        format!("its receipt names this program, the recipe {} and this trailer, over the sources {}", short(&recipe), short(&b.tree_hash)),
        format!("not proven: {} sealed tests; {}", receipt.tests.seal_count, if quoted { "the receipt carries a TPM quote, which nonos dev publish checks" } else { "no TPM quote, which nonos dev publish adds on a machine with a TPM" }),
    ])
}
