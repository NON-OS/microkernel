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

//! What `nonos dev build` decides before its run, from the bytes of the
//! folder alone: a template app passes with the archive, tree hash and
//! recipe the build records, and every refusal is its own line, naming the
//! file, the line, the phrases or the limit it is about.

use nonos_dev::{check_build, over, scaffold, tar, Language, Recipe, TREE_DOMAIN};

fn hello() -> Vec<(&'static str, String)> {
    scaffold("hello", Language::Rust).unwrap()
}

fn refs<'a>(files: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a [u8])> {
    files.iter().map(|(p, t)| (*p, t.as_bytes())).collect()
}

#[test]
fn a_template_app_passes_with_what_the_build_records() {
    let files = hello();
    let text = &files.iter().find(|(p, _)| *p == "app.manifest").unwrap().1;
    let c = check_build("hello", text.as_bytes(), &refs(&files)).unwrap();
    assert_eq!(c.ceiling, c.manifest.required | c.manifest.optional);
    assert_eq!(c.recipe, Recipe::for_language(Language::Rust, "hello").digest().unwrap());
    assert_eq!(c.archive, tar(&refs(&files)).unwrap());
    assert_eq!(Some(c.tree), over(TREE_DOMAIN, &refs(&files)));
    assert!(c.script.contains("cargo build --release --offline"));
}

fn refused(text: &str, sources: &[(&str, &[u8])]) -> String {
    check_build("hello", text.as_bytes(), sources).err().expect("refused")
}

const OK: &str = "name: hello\nlanguage: rust\nneeds: run\n";

#[test]
fn each_refusal_is_its_own_line() {
    let main: &[(&str, &[u8])] = &[("src/main.rs", b"fn main() {}")];
    assert_eq!(
        refused("name: hello\nlanguage: rust\nneeds: run, fly\n", main),
        "nonos dev build: hello/app.manifest does not read, line 3: \
         a phrase is not one userland/nonos_dev/src/words.rs lists"
    );
    assert_eq!(
        refused("name: hello\nlanguage: rust\nneeds: run, use the network\n", main),
        "nonos dev build: hello asks for use the network, which this machine alone \
         cannot tag; that needs a developer root"
    );
    assert_eq!(
        refused("name: hello\nlanguage: c\nneeds: run\n", main),
        "nonos dev build: a c app is not built on this machine yet; a rust one is"
    );
    let big = vec![0u8; nonos_dev::SOURCES_MAX + 1];
    assert_eq!(
        refused(OK, &[("blob", &big)]),
        "nonos dev build: hello/ holds more than a build is given (1 MiB)"
    );
    assert_eq!(
        refused(OK, &[("../up", b"x")]),
        "nonos dev build: a file in hello/ has a name an archive cannot carry"
    );
    assert_eq!(
        refused("name: other\nlanguage: rust\nneeds: run\n", main),
        "nonos dev build: hello/app.manifest names other; rename one"
    );
    let exactly: &[(&str, &[u8])] = &[("blob", &big[1..])];
    assert!(check_build("hello", OK.as_bytes(), exactly).is_ok(), "1 MiB less one byte is given");
}
