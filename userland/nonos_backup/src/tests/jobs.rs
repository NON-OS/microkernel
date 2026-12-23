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

//! The keyring's jobs: a file made of the words opens to them; a check
//! tells the wallet's own words from others and from a refusal; the words
//! as text are the phrase every wallet types.

use alloc::vec::Vec;

use super::{file, salt, words, DAY, PASSWORD, TEST};
use crate::format::Refused;
use crate::job::{left, run, text, Done, Job, KEPT_MS};

fn check(f: Vec<u8>, password: &[u8], words: Vec<u8>) -> Done {
    run(Job::Check { file: f, password: password.to_vec(), words }, TEST, &mut || {})
}

#[test]
fn a_made_file_opens_to_the_words_and_a_check_tells_what_it_holds() {
    let job = Job::Seal {
        words: words(),
        password: PASSWORD.to_vec(),
        salt: salt(7),
        fingerprint: [1; 4],
        day: DAY,
    };
    let Done::File(f) = run(job, TEST, &mut || {}) else { panic!("no file") };
    assert_eq!(check(f.clone(), PASSWORD, words()), Done::Same);
    let mut other = words();
    other[0] = b'b';
    assert_eq!(check(f.clone(), PASSWORD, other), Done::Other, "another wallet's words");
    assert_eq!(check(f.clone(), b"not the password", words()), Done::Refused(Refused::Locked));
    assert_eq!(check(f[..40].to_vec(), PASSWORD, words()), Done::Refused(Refused::Damaged));
    let long = Job::Seal {
        words: alloc::vec![b'a'; 513],
        password: PASSWORD.to_vec(),
        salt: salt(8),
        fingerprint: [1; 4],
        day: DAY,
    };
    assert_eq!(run(long, TEST, &mut || {}), Done::Failed);
    assert_eq!(f[..43], file(7)[..43], "the salt drawn for it, beside the cost");
}

#[test]
fn each_outcome_has_its_own_code() {
    let all = [
        Done::File(Vec::new()),
        Done::Same,
        Done::Other,
        Done::Refused(Refused::NotABackup),
        Done::Refused(Refused::Version),
        Done::Refused(Refused::Damaged),
        Done::Refused(Refused::Locked),
        Done::Failed,
    ];
    let codes: Vec<u8> = all.iter().map(Done::code).collect();
    assert_eq!(codes, (0..8).collect::<Vec<u8>>());
}

#[test]
fn the_words_as_text_are_the_phrase_lower_case_one_space_between() {
    let art = nonos_hd::bip39::word_index(b"art").unwrap();
    let mut indices = alloc::vec![0u16; 23];
    indices.push(art);
    assert_eq!(text(&indices).unwrap(), words());
    assert_eq!(text(&[2048]), None, "no such word");
}

#[test]
fn a_finished_job_whose_owner_ended_or_waited_too_long_is_dropped() {
    assert!(left(1_000, 1_001, false), "a restarted wallet's old job");
    assert!(left(1_000, 1_000 + KEPT_MS, true), "kept no longer than KEPT_MS");
    assert!(!left(1_000, 1_000 + KEPT_MS - 1, true), "its owner may still take it");
    assert!(!left(1_000, 900, true), "a clock read before it finished keeps it");
}
