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

//! The holder token of LocalSign made and carried where the sign and hold
//! pages of the ADR 0006 plan say: three constructors at four call sites,
//! the shared spawn, the terminal run and `spawn_next` passing none, the
//! token in no spec, window table, manifest, `static` or process record,
//! and a kind of it built only by the token and read only off a record the
//! token made, in tool_parent.rs alone.

use super::holder_call_tests::made;
use super::{at, body, lines_with};

const HOLDER: &str = include_str!("../../../../../src/userspace/sign_holder.rs");
const INSTALL: &str = include_str!("../../../../../src/userspace/capsule_linux/install.rs");
const TERM_RUN: &str = include_str!("../../../../../src/userspace/capsule_linux/terminal/run.rs");
const TERMINAL: &str = include_str!("../../../../../src/userspace/capsule_terminal/spawn.rs");
const PROOF: &str = include_str!("../../../../../src/userspace/capsule_spawn_proof/spawn.rs");
const INSTANCE: &str =
    include_str!("../../../../../src/kernel_core/process_spawn/capsule_spawn/instance/spawn.rs");
const SPEC: &str =
    include_str!("../../../../../src/kernel_core/process_spawn/capsule_spawn/spec.rs");

/// The functions of sign_holder.rs, each as its head line must read.
const FNS: [&str; 4] = [
    "pub(in crate::userspace) fn linux_install() -> Self {",
    "pub(in crate::userspace) fn terminal() -> Self {",
    "pub(in crate::userspace) fn spawn_proof() -> Self {",
    "pub(crate) fn kind(&self) -> HolderKind {",
];

/// What `holder`, the text of sign_holder.rs, does beyond its three
/// constructors and its reader: a fourth way to make a token is one.
fn beyond_three(holder: &str) -> Vec<String> {
    let mut out = Vec::new();
    let heads: Vec<&str> = holder.lines().map(str::trim).filter(|l| l.contains("fn ")).collect();
    if heads != FNS {
        out.push(format!("its functions are {heads:?}"));
    }
    let built = holder.matches("{ kind: HolderKind::").count();
    if built != 3 || holder.matches("kind: ").count() != 4 {
        out.push(format!("{built} struct literals of the token"));
    }
    if holder.contains("Self::") || holder.matches("-> Self").count() != 3 {
        out.push(String::from("a constructor called or added inside the type"));
    }
    out
}

#[test]
fn three_constructors_each_called_at_its_own_sites_alone() {
    let found = beyond_three(HOLDER);
    assert!(found.is_empty(), "{found:?}");
    let free = "\npub(crate) fn handed() -> LocalSignHolder {\n    \
                LocalSignHolder { kind: HolderKind::Terminal }\n}\n";
    assert!(!beyond_three(&format!("{HOLDER}{free}")).is_empty(), "a free fn is not seen");
    let calls = made();
    let want: &[(&str, &str, usize)] = &[
        ("userspace/capsule_linux/install.rs", "LocalSignHolder::linux_install()", 1),
        ("userspace/capsule_terminal/spawn.rs", "LocalSignHolder::terminal()", 2),
        ("userspace/capsule_spawn_proof/spawn.rs", "LocalSignHolder::spawn_proof()", 1),
    ];
    assert_eq!(calls.len(), 4, "{calls:?}");
    for (file, call, n) in want {
        let here = calls.iter().filter(|(f, l)| f == file && l.contains(call)).count();
        assert_eq!(here, *n, "{call} in {file}: {calls:?}");
    }
    let install = body(INSTALL, "fn spawn_install_role(");
    assert!(install
        .contains("spawn_role(&INSTALL, Some(argv), Some(LocalSignHolder::linux_install()))"));
    assert!(body(INSTALL, "pub fn spawn_install(").contains("spawn_install_role(argv)"));
    assert!(body(INSTALL, "pub fn spawn_uninstall(").contains("spawn_install_role(vec!["));
    let window = body(TERMINAL, "pub fn spawn_terminal_instance(");
    assert!(window.contains("spawn_next_held(&app, Some(LocalSignHolder::terminal()))"));
    let boot = body(TERMINAL, "pub fn spawn_terminal_capsule(");
    assert!(boot.contains("holder: Some(LocalSignHolder::terminal())"));
    assert!(body(PROOF, "pub fn spawn_spawn_proof_capsule(")
        .contains("holder: Some(LocalSignHolder::spawn_proof())"));
}

#[test]
fn the_shared_spawn_the_terminal_run_and_spawn_next_pass_none() {
    assert!(body(INSTALL, "fn spawn(role: &Role").contains("spawn_role(role, Some(argv), None)"));
    assert!(TERM_RUN.contains("match spawn_role(&TERMINAL[slot], None, None) {"));
    let next = body(INSTANCE, "pub fn spawn_next(");
    assert!(next.contains("spawn_next_held(app, None)"), "{next}");
    assert_eq!(INSTANCE.matches("spawn_next_held(").count(), 2, "one definition, one call");
}

#[test]
fn the_token_is_neither_copied_nor_kept() {
    let at_type = at(HOLDER, "pub(crate) struct LocalSignHolder {");
    let before = &HOLDER[..at_type];
    assert!(!before.contains("#[derive"), "the token derives a trait");
    assert!(HOLDER[at_type..].contains("{\n    kind: HolderKind,\n}"), "its field is not private");
    for t in ["Clone", "Copy", "Default"] {
        let imp = lines_with(&format!("impl {t} for LocalSignHolder"));
        assert!(imp.is_empty(), "{imp:?}");
    }
    let kept = lines_with("LocalSignHolder");
    for (file, line) in &kept {
        assert!(!line.contains("static "), "{file} keeps a token in a static: {line}");
        assert!(!file.starts_with("security/capsule_manifest"), "{file} names the token");
    }
    let spec = at(SPEC, "pub struct CapsuleSpecVerified");
    assert!(!SPEC[spec..].contains("LocalSignHolder"), "a spec carries the token");
    let app = body(INSTANCE, "pub struct InstanceSpawn {");
    assert!(!app.contains("holder"), "a window table carries the token");
}
