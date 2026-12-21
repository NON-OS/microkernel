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
//! The bound is applied by the loader itself: both paths `MkCapsuleLoad`
//! reaches, `load_capsule_from_vfs` from the heap and the staged start of a
//! broker, check it through `named` before the spawn, with the same
//! requested set the spawn is given.

const LOAD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/"
);

/// The code of a loader file with every comment removed, line and block alike.
fn code(file: &str) -> String {
    let src = std::fs::read_to_string(format!("{LOAD}{file}")).expect("the loader source");
    let mut out = String::new();
    let mut rest = src.as_str();
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        let end = rest[at..].find("*/").expect("a closed block comment");
        rest = &rest[at + end + 2..];
    }
    out.push_str(rest);
    out.lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<String>()
        .split_whitespace()
        .collect()
}

#[test]
fn the_loader_checks_the_bound_before_it_spawns() {
    let rule = code("named.rs");
    let at = |s: &str| rule.find(s).unwrap_or_else(|| panic!("the loader lost `{s}`"));
    let names = at("super::names::check(service.0,reply.0,");
    let asked =
        at("letrequested=super::asked::within_manifest(manifest,requested_caps,service.0)?;");
    let check = at("super::bound::check(manifest,requested,on_behalf_of,service.0)?;");
    assert!(
        names < asked && asked < check,
        "the manifest check sits between the names and the bound"
    );
    assert!(check < at("Ok(Named{service,reply,requested})"), "no set past the bound");
    assert_eq!(rule.matches("bound::check(").count(), 1, "one check");
    for (file, call, spawn, given) in [
        (
            "spawn.rs",
            "super::named::named(&manifest,requested_caps,on_behalf_of)?;",
            "spawn_verified_as(",
            "requested_caps:requested,",
        ),
        (
            "staged.rs",
            "letnamed=named(&manifest,requested_caps,on_behalf_of)?;",
            "spawn_staged(",
            "requested_caps:named.requested,",
        ),
    ] {
        let code = code(file);
        let at = |s: &str| code.find(s).unwrap_or_else(|| panic!("{file} lost `{s}`"));
        assert!(at(call) < at(spawn), "{file}: the bound is checked before the spawn");
        assert!(at(given) < at(spawn), "{file}: the spawn gets the checked set");
        assert_eq!(code.matches(spawn).count(), 1, "{file}: one spawn, after the check");
        assert_eq!(
            code.matches("requested_caps&").count(),
            0,
            "{file}: no silent narrowing of the request"
        );
    }
}
