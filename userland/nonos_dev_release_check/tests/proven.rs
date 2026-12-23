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

//! What `nonos dev prove` says of a built folder: the fold of its trailer
//! and what its receipt names, said with what is not proven; and a line of
//! its own for a file that does not read or a misnamed manifest.

pub mod support;

use nonos_dev_release_check::{proven, Out};
use support::proven::{built, say, text};
use support::{app, PROGRAM, RECIPE};

fn hex(b: &[u8]) -> String {
    b[..8].iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn a_build_is_proven_and_what_it_does_not_prove_is_said() {
    let a = built(RECIPE);
    let lines = say(&a, nonos_dev::recipe_text(&RECIPE).as_bytes()).unwrap();
    assert_eq!(lines.len(), 4);
    let caps = a.required.count_ones();
    assert!(lines[0].starts_with("hello: proven: its trailer folds to the developer root"));
    assert!(
        lines[0].contains(&hex(&a.root))
            && lines[0].contains(&hex(blake3::hash(PROGRAM).as_bytes()))
    );
    assert!(lines[0].contains(&format!("exactly the {caps} capabilities")));
    assert!(lines[1].contains("in the clear") && lines[1].contains("not a zero-knowledge proof"));
    assert!(lines[2].contains(&hex(&RECIPE)) && lines[2].contains(&hex(&[2; 32])));
    assert_eq!(
        lines[3],
        "not proven: 0 sealed tests; no TPM quote, which nonos dev publish adds on a machine with a TPM"
    );
    let quoted = app(PROGRAM);
    let lines = say(&quoted, nonos_dev::recipe_text(&RECIPE).as_bytes()).unwrap();
    assert!(lines[3].ends_with("the receipt carries a TPM quote, which nonos dev publish checks"));
}

#[test]
fn each_file_that_does_not_read_and_a_misnamed_manifest_have_their_own_line() {
    let a = built(RECIPE);
    let hex = nonos_dev::recipe_text(&RECIPE);
    let again =
        |f: &str| format!("nonos dev prove: hello/out/hello.{f} does not read; build it again");
    let out = Out {
        program: &a.program,
        recipe: hex.as_bytes(),
        trailer: &a.trailer,
        root: &a.root,
        receipt: &a.receipt,
    };
    assert_eq!(
        proven("hello", &text("hello"), &Out { recipe: b"+a", ..out }),
        Err(again("recipe"))
    );
    assert_eq!(
        proven("hello", &text("hello"), &Out { root: &a.root[..31], ..out }),
        Err(again("root"))
    );
    let cut = &a.receipt[..8];
    assert_eq!(
        proven("hello", &text("hello"), &Out { receipt: cut, ..out }),
        Err(again("receipt"))
    );
    assert_eq!(
        proven("hello", &text("other"), &out),
        Err("nonos dev prove: hello/app.manifest names other; rename one".into())
    );
}
