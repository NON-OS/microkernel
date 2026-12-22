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

//! The reason a `[CAP-DENY] copy` line gives for each refusal of the copy
//! rule (copy_rule.rs, Refused::reason): what the refusal is, never the bare
//! name of the variant, and no two refusals alike.

use super::copy_rule::{admit_copy, Parent, Refused};

const ALL: [Refused; 4] = [Refused::Unknown, Refused::NotSelf, Refused::MissingCap, Refused::Limit];

#[test]
fn a_copy_one_byte_off_is_logged_as_an_image_admitted_on_no_boot() {
    let image = b"\x7fELF spawn_proof".to_vec();
    let mut flipped = image.clone();
    flipped[7] ^= 1;
    let parent = Parent {
        measured: *blake3::hash(&image).as_bytes(),
        holds: 0x59,
        registers_service: false,
        copies_alive: 0,
    };
    let r = admit_copy(&parent, blake3::hash(&flipped).as_bytes(), None);
    assert_eq!(r, Err(Refused::Unknown));
    assert_eq!(
        Refused::Unknown.reason(),
        "its measurement is that of no program admitted this boot"
    );
}

#[test]
fn every_refusal_names_itself_in_words_and_none_reads_as_another() {
    for (i, r) in ALL.iter().enumerate() {
        let said = r.reason();
        assert_ne!(said, format!("{r:?}"), "{r:?} is logged by its variant name");
        assert!(said.contains(' '), "{r:?}: {said}");
        for other in &ALL[i + 1..] {
            assert_ne!(said, other.reason(), "{r:?} and {other:?} read alike");
        }
    }
}

#[test]
fn the_copy_spawn_logs_the_reason_and_not_the_variant() {
    let src = include_str!(
        "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs"
    );
    let line = src.lines().find(|l| l.contains("[CAP-DENY] copy:")).unwrap_or_default();
    assert!(line.contains("refused: {}\", r.reason()"), "{line}");
    assert!(!line.contains("{r:?}"), "{line}");
}
