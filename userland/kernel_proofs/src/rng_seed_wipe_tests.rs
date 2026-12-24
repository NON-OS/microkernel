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

//! The seed the global generator starts from is wiped in its own buffer
//! once the generator holds it, read from src as it ships: the wipe names
//! the binding the seed was collected into, comes after the generator is
//! made from it and before the call returns, with the fences the wipe
//! there uses, and no copy of the seed is made to be wiped in its place.
//! A scheduled reseed wipes the entropy it drew, what it folded that with
//! and the new seed, each in its own buffer, once the generator holds it.
//! The values are never read: only the code that holds them.

const INIT: &str = include_str!("../../../src/crypto/util/rng/global/init.rs");

fn at(text: &str, needle: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("missing `{needle}`"))
}

#[test]
fn the_seed_is_wiped_where_it_was_collected_once_the_generator_holds_it() {
    let collected = at(INIT, "let mut seed = match collect_seed_entropy_secure() {");
    let made = at(INIT, "let rng = ChaChaRng::new(seed);");
    let wiped = at(INIT, "secure_zero(&mut seed[..]);");
    let fenced = at(&INIT[wiped..], "compiler_fence();\n            memory_fence();") + wiped;
    let returned = at(&INIT[collected..], "Ok(())") + collected;
    assert!(collected < made && made < wiped && wiped < fenced && fenced < returned);
}

#[test]
fn no_copy_of_the_seed_is_wiped_in_its_place() {
    let body = &INIT[at(INIT, "pub fn init_rng()")..at(INIT, "pub(crate) fn ensure_initialized()")];
    for line in body.lines() {
        let l = line.trim();
        assert!(!(l.starts_with("let") && l.ends_with("= seed;")), "a copy of the seed: {l}");
    }
    assert_eq!(body.matches("secure_zero(").count(), 1, "one wipe, on the seed itself");
}

const RESEED: &str = include_str!("../../../src/crypto/util/rng/global/reseed.rs");

#[test]
fn a_reseed_wipes_its_entropy_the_fold_and_the_new_seed_once_the_generator_holds_it() {
    let drawn = at(RESEED, "let Ok(mut fresh) = collect_seed_entropy_secure() else {");
    let seed = at(RESEED, "let mut seed = sha256(&both);");
    let held = at(RESEED, "rng.reseed(seed);");
    assert!(drawn < seed && seed < held);
    let tail = &RESEED[held..];
    for wipe in ["secure_zero(&mut fresh);", "secure_zero(&mut both);", "secure_zero(&mut seed);"] {
        assert!(tail.contains(wipe), "the reseed leaves out `{wipe}`");
    }
    assert!(
        !tail[..at(tail, "\n}\n")].contains("return"),
        "no way out between the reseed and the wipes"
    );
    assert!(!RESEED.contains("rng.reseed(sha256("), "the new seed has a buffer of its own to wipe");
}
