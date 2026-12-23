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

//! Who may make a verdict, read over every kernel source: `Proved` and
//! `Admitted` are filled in their own files and image/measured.rs alone, made
//! through `of` only by the checks over an image, never renamed to slip past
//! this reading, and no field of one is set in a sibling file.

use super::measured_tests::{only, read, tree, IMAGE, SPAWN};
use super::tokens::{aliased, code, followed, ident, in_macro, renames, step_to};

const ADMITTED: &str = "security/capsule_attest/admitted.rs";

#[test]
fn a_verdict_is_filled_only_in_its_own_file_and_image_rs() {
    let proved = "security/capsule_attest/proved.rs";
    assert_eq!(followed("Proved", |r| r.starts_with('{')), [IMAGE, proved]);
    assert_eq!(followed("Admitted", |r| r.starts_with('{')), [ADMITTED]);
    only("Self { measurement", &[IMAGE, ADMITTED]);
    assert!(read(IMAGE).contains("Self { measurement: image.digest, authority }"));
    assert!(read(ADMITTED).contains("Self { measurement: *image.digest(), authority }"));
    assert!(
        read(proved).contains("    pub(super) measurement: [u8; 32],\n    pub(super) authority:")
    );
    assert!(read(ADMITTED).contains("    measurement: [u8; 32],\n    authority: Authority,\n}"));
}

#[test]
fn a_verdict_is_made_through_of_only_by_the_checks() {
    let of = |r: &str| step_to(r, "of");
    assert_eq!(followed("Proved", of), ["security/capsule_attest/verify.rs"]);
    let admitters = ["security/dev_roots/release.rs", "security/local_build/sign.rs"];
    assert_eq!(followed("Admitted", of), admitters);
    let copy = format!("{SPAWN}from_vfs/load/copy_child.rs");
    assert_eq!(followed("Admitted", |r| step_to(r, "of_parent")), std::slice::from_ref(&copy));
    assert_eq!(followed("of_parent", |r| r.starts_with('(')), [copy, ADMITTED.to_string()]);
    // The record is the registry answer for a pid: no caller hands one in.
    assert!(read(ADMITTED).contains(
        "        parent_pid: u32,
    ) -> Option<(AttestedCapsule, Option<Self>)> {"
    ));
    assert!(read(ADMITTED).contains("        let parent = attested_of(parent_pid)?;"));
    // The compiler holds `of` to the security tree; this reading holds the rest.
    assert!(read(IMAGE).contains("pub(in crate::security) fn of(image: &MeasuredImage<'_>"));
    assert!(read(ADMITTED).contains("pub(in crate::security) fn of(image: &MeasuredImage<'_>"));
    let load = read(&format!("{SPAWN}from_vfs/load/mod.rs"));
    assert!(load.contains("#[cfg(feature = \"nonos-dev-attest\")]\nmod tool_child;"));
}

#[test]
fn no_verdict_or_image_or_maker_is_renamed_or_passed_to_a_macro() {
    let sources: Vec<(String, String)> = tree().into_iter().map(|(p, t)| (p, code(&t))).collect();
    for word in ["Proved", "Admitted", "MeasuredImage", "of_parent"] {
        assert_eq!(followed(word, renames), Vec::<String>::new(), "{word} as");
        for (path, text) in &sources {
            assert!(!aliased(text, word), "{path}: a type alias of {word}");
            assert!(!in_macro(text, word), "{path}: {word} inside a macro call");
        }
    }
}

#[test]
fn no_field_of_a_verdict_is_touched_in_capsule_attest_but_by_its_accessor() {
    // Outside capsule_attest the fields are closed and the compiler refuses.
    let own = [IMAGE, ADMITTED, "security/capsule_attest/proved.rs"];
    let siblings = tree().into_iter().filter(|(path, _)| {
        path.starts_with("security/capsule_attest/") && !own.contains(&path.as_str())
    });
    for (path, text) in siblings {
        let text = code(&text);
        for field in [".measurement", ".authority"] {
            let bare = text.match_indices(field).map(|(at, _)| &text[at + field.len()..]);
            let touched = bare.filter(|r| !r.starts_with(ident)).any(|r| !r.starts_with('('));
            assert!(!touched, "{path} touches {field} other than through its accessor");
        }
    }
}
