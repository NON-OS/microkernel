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
//! What a build keeps: a failed run and a run that wrote no program ask for
//! no tag; without LocalSign (a release terminal) the kernel refuses the tag,
//! nothing is kept and the line says why; with both tags, both are kept.

use nonos_dev::{judge, NotKept, NO_LOCAL_SIGN};

const ELF: &[u8] = b"\x7fELF\x02\x01\x01";

#[test]
fn without_local_sign_nothing_is_kept_and_the_line_says_why() {
    let mut asked = Vec::new();
    let mut refuse = |caps: u64| -> Result<Vec<u8>, i64> {
        asked.push(caps);
        Err(NO_LOCAL_SIGN)
    };
    let got = judge(0, ELF, &mut refuse, 0x59, 0x59);
    assert_eq!(got, Err(NotKept::NotTagged(NO_LOCAL_SIGN)));
    assert_eq!(asked, vec![0x59]);
    let line = NotKept::NotTagged(NO_LOCAL_SIGN).says("hello");
    assert!(line.contains("holds no LocalSign") && line.contains("out/ is as it was"), "{line}");
}

#[test]
fn no_tag_is_asked_for_a_failed_run_or_no_program() {
    let mut asked = 0;
    let mut count = |_: u64| -> Result<Vec<u8>, i64> {
        asked += 1;
        Ok(vec![1])
    };
    assert_eq!(judge(101, ELF, &mut count, 1, 1), Err(NotKept::Failed(101)));
    assert_eq!(judge(0, b"error: no", &mut count, 1, 1), Err(NotKept::NoProgram));
    assert_eq!(judge(0, b"", &mut count, 1, 1), Err(NotKept::NoProgram));
    assert_eq!(asked, 0);
}

#[test]
fn both_tags_kept_over_what_it_needs_and_its_ceiling() {
    let mut tag = |caps: u64| -> Result<Vec<u8>, i64> { Ok(caps.to_le_bytes().to_vec()) };
    let (start, top) = judge(0, ELF, &mut tag, 0x19, 0x59).expect("tagged");
    assert_eq!((start, top), (0x19u64.to_le_bytes().to_vec(), 0x59u64.to_le_bytes().to_vec()));
    let mut second_refused = |caps: u64| if caps == 0x59 { Err(-13) } else { Ok(vec![0]) };
    assert_eq!(judge(0, ELF, &mut second_refused, 0x19, 0x59), Err(NotKept::NotTagged(-13)));
}
