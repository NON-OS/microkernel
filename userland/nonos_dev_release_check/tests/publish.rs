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

//! What `nonos dev publish` holds a built folder to before it asks anyone:
//! a quoted receipt reads back as the one its build wrote, a program its
//! trailer does not prove is refused, and every file that does not read
//! gets its own line, as does a manifest naming another app.

pub mod support;

use nonos_dev_release_check::{publish_manifest, publishable, Out};
use nonos_hash::sha256;
use nonos_receipt::{build_shape, BuildValues};
use support::{app, MANIFEST, OTHER, PROGRAM, RECIPE};

fn out<'a>(a: &'a support::App, recipe: &'a [u8]) -> Out<'a> {
    Out { program: &a.program, recipe, trailer: &a.trailer, root: &a.root, receipt: &a.receipt }
}

fn manifest() -> nonos_dev::Manifest {
    let text = String::from_utf8(MANIFEST.to_vec()).unwrap().replace("app-name", "hello");
    publish_manifest("hello", text.as_bytes()).unwrap()
}

#[test]
fn a_quoted_receipt_reads_back_as_the_one_of_the_build() {
    let a = app(PROGRAM);
    let hex = nonos_dev::recipe_text(&RECIPE);
    let p = publishable("hello", &manifest(), &out(&a, hex.as_bytes())).unwrap();
    let built = build_shape(&BuildValues {
        elf_digest: *blake3::hash(PROGRAM).as_bytes(),
        tree_hash: [2; 32],
        recipe_digest: RECIPE,
        trailer_digest: sha256(&a.trailer),
    })
    .encode()
    .unwrap();
    assert_ne!(a.receipt, built, "the fixture is quoted");
    assert_eq!((p.receipt, p.recipe, p.root), (built, RECIPE, a.root));
}

#[test]
fn a_program_its_trailer_does_not_prove_is_refused() {
    let mut a = app(PROGRAM);
    a.program = OTHER.to_vec();
    let hex = nonos_dev::recipe_text(&RECIPE);
    let why = publishable("hello", &manifest(), &out(&a, hex.as_bytes())).err().unwrap();
    assert_eq!(
        why,
        "nonos dev publish: hello/out/hello is not the program its trailer proves; build it again"
    );
}

#[test]
fn each_file_that_does_not_read_has_its_own_line() {
    let a = app(PROGRAM);
    let hex = nonos_dev::recipe_text(&RECIPE);
    let again =
        |f: &str| format!("nonos dev publish: hello/out/hello.{f} does not read; build it again");
    let m = manifest();
    assert_eq!(publishable("hello", &m, &out(&a, b"+a")).err().unwrap(), again("recipe"));
    let short = Out { root: &a.root[..31], ..out(&a, hex.as_bytes()) };
    assert_eq!(publishable("hello", &m, &short).err().unwrap(), again("root"));
    let cut = Out { receipt: &a.receipt[..8], ..out(&a, hex.as_bytes()) };
    assert_eq!(publishable("hello", &m, &cut).err().unwrap(), again("receipt"));
    let other = String::from_utf8(MANIFEST.to_vec()).unwrap().replace("app-name", "other");
    assert_eq!(
        publish_manifest("hello", other.as_bytes()).err().unwrap(),
        "nonos dev publish: hello/app.manifest names other; rename one"
    );
}
