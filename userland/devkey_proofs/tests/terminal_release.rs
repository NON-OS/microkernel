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
//! The steps of `nonos dev publish` with a quote (ADR 0003), held to the
//! The Terminal side of an app imported from another machine, held on the
//! shipping source: a folder built here always starts as built here; an
//! imported one is checked against its signed listing before the store is
//! answered and again before each start; the release form is started with
//! the bytes and the caps the check handed back; and the store is answered
//! with the record or the sentence of the refusal, never a start.

const DIR: &str = "../../capsule_terminal/src/";
const IMPORTED: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/imported.rs");
const START: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/start.rs");
const RELEASE: &str =
    include_str!("../../capsule_terminal/src/command/builtin/dev/start_release.rs");
const STORE: &str = include_str!("../../capsule_terminal/src/term/terminal/store_start.rs");
const ANSWER: &str = include_str!("../../capsule_terminal/src/term/terminal/release_start.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("no {needle} in {DIR}"))
}

#[test]
fn a_folder_built_here_never_starts_as_imported() {
    assert!(IMPORTED.contains("file(&layout::listing(name)) && !file(&layout::start_tag(name))"));
    let built = at(STORE, "if installed(self.cur(), name) {");
    assert!(built < at(STORE, "} else if imported_home(self.cur(), name) {"));
    let imported = at(START, "if imported(pid(state), &abspath(state, name.as_bytes()), name) {");
    assert!(imported < at(START, "let caps = manifest(state, \"run\", name)?.required;"));
}

#[test]
fn the_listing_is_verified_and_the_files_checked_before_anything_is_used() {
    let listed = at(IMPORTED, "let Some(l) = listed(&index, name) else {");
    let program = at(IMPORTED, "let program = read(&layout::program(name), PROGRAM_MAX)?;");
    let check = at(IMPORTED, "check(&l.release(), &program, &trailer, &receipt)");
    assert!(listed < program && program < check);
    assert!(IMPORTED.contains("Ok(Imported { program, publisher: l.publisher, checked })"));
}

#[test]
fn the_release_form_starts_the_checked_bytes_with_the_checked_caps() {
    let check = at(RELEASE, "let i = checked(pid(state), &dir, name)");
    let spawn = at(RELEASE, "release_spawn(&program, i.checked.caps, &blob, route)");
    assert!(check < spawn);
    let program = "Release { elf: &i.program, root: &dir, trailer: &i.checked.trailer }";
    assert!(RELEASE.contains(program));
}

#[test]
fn the_store_is_answered_with_the_record_or_the_refusal_and_never_a_start() {
    let enrol = &ANSWER[at(ANSWER, "fn store_enrol(")..at(ANSWER, "fn store_release(")];
    assert!(enrol.contains("checked_home(self.cur(), name)"));
    assert!(
        enrol.contains("Some(record) => enrol(seq, &Enrol { publisher: i.publisher, record }),")
    );
    assert!(enrol.contains("Err(sentence) => refused(seq, &sentence),"));
    assert!(!enrol.contains("hand_run") && !enrol.contains("answer(seq"));
    let imported = &STORE[at(STORE, "} else if imported_home(self.cur(), name) {")..];
    assert!(imported[..at(imported, "} else {")].contains("return false;"));
}

#[test]
fn a_release_start_is_read_first_and_runs_only_an_imported_app() {
    let release = at(STORE, "if let Some((seq, name)) = parse_start_release(frame) {");
    assert!(release < at(STORE, "let Some((seq, name)) = parse_request(frame) else {"));
    let start = &ANSWER[at(ANSWER, "fn store_release(")..];
    assert!(start.contains("true => self.hand_run(name),"));
    assert!(start.contains("false => (Status::NotInstalled, false),"));
}
