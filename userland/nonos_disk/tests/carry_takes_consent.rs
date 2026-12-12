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
//! The consent to run what a machine installs, given in setup on the boot
//! that installs, reaches the new disk as the token setup restores it from,
//! so the installed system runs what it installs, as setup said. A token
//! that is not one, or one with no answers beside it, stays behind.

#[path = "common/fake_vfs.rs"]
mod fake_vfs;
#[path = "common/vfs/mod.rs"]
mod vfs;

extern crate alloc;

use fake_vfs::FakeVfs;
use nonos_disk::gather;
use nonos_policy_proto::setup_record::{Answers, Name, Tier, DONE};

const TOKEN: [u8; 32] = [7u8; 32];

fn answers() -> Vec<u8> {
    let (username, qwen_tier) = (Name::new(b"ada").unwrap(), Tier::new(b"small").unwrap());
    Answers { keyboard_layout: 2, timezone: -5, wallpaper: 3, username, qwen_tier }
        .encode()
        .to_vec()
}

fn carried(staged: Option<&[u8]>, with_answers: bool) -> Vec<(String, Vec<u8>)> {
    let mut v = FakeVfs::default();
    if with_answers {
        v.put("/nonos/setup/answers", &answers());
    }
    if let Some(t) = staged {
        v.put("/nonos/setup/consent", t);
    }
    vfs::load(gather(&mut v).store.bytes())
}

#[test]
fn the_consent_given_in_setup_travels_as_its_token() {
    let want = [
        ("/nonos/setup/answers", answers()),
        ("/nonos/setup/done", DONE.to_vec()),
        ("/nonos/consent/local.token", TOKEN.to_vec()),
    ];
    assert_eq!(carried(Some(&TOKEN), true), want.map(|(n, d)| (n.to_string(), d)));
}

#[test]
fn a_token_that_is_not_one_stays_behind() {
    for bad in [&[0u8; 32][..], &TOKEN[..31], &[7u8; 33][..], &[][..]] {
        let files = carried(Some(bad), true);
        assert!(files.iter().all(|(n, _)| !n.starts_with("/nonos/consent")), "{}", bad.len());
        assert_eq!(files.len(), 2, "the answers and the marker still travel");
    }
}

#[test]
fn no_token_travels_without_the_answers_beside_it() {
    assert!(carried(Some(&TOKEN), false).is_empty());
}

#[test]
fn no_consent_given_carries_none() {
    assert_eq!(carried(None, true).len(), 2);
}
