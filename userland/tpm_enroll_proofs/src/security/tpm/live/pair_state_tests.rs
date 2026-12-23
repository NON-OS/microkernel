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

//! The rollback floor as the setup screen says it, on a real TPM 2.0: each
//! state the pair can be in, by commands that read and none that write.

use super::floor_release::here;
use super::swtpm::Swtpm;
use super::tools::{attempt, tool};
use crate::loader_floor::floor_seq::raise_with;
use crate::loader_floor::pair::BOOT;
use crate::loader_floor::pair_state::{pair_state_with, PairState};
use crate::security::tpm::transact;

const NV_READ_PUBLIC: u32 = 0x169;
const NV_READ: u32 = 0x14E;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the swtpm of the test, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

fn reads_only(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    let code = u32::from_be_bytes(cmd[6..10].try_into().unwrap());
    assert!([NV_READ_PUBLIC, NV_READ].contains(&code), "sent {code:#x}");
    submit(cmd, out)
}

fn indices(t: &Swtpm) -> Vec<u8> {
    tool(Some(t), "tpm2_nvreadpublic", &[])
}

#[test]
fn the_screen_says_the_pair_as_it_stands_and_leaves_it_so() {
    let Some(t) = Swtpm::start("the_screen_says_the_pair_as_it_stands_and_leaves_it_so") else {
        return;
    };
    let p = here(&t);
    let state = || pair_state_with(reads_only, &p.key_name(), BOOT);
    let before = indices(&t);
    assert_eq!(state(), PairState::NotStarted);
    assert_eq!(indices(&t), before, "nothing was defined");

    for floor in [1, 4] {
        assert!(raise_with(submit, &p, floor));
        assert_eq!(state(), PairState::Kept(floor));
    }
    /* The saves of kernel setup are counted elsewhere and say nothing here. */
    tool(
        Some(&t),
        "tpm2_nvdefine",
        &["0x01000010", "-C", "o", "-a", "nt=counter|authread|authwrite", "-s", "8"],
    );
    tool(Some(&t), "tpm2_nvincrement", &["0x01000010"]);
    assert_eq!(state(), PairState::Kept(4));

    let other = [0x0B; 34];
    assert_eq!(pair_state_with(reads_only, &other, BOOT), PairState::Unreadable, "not its own");

    assert!(attempt(&t, "tpm2_nvundefine", &["0x01000023", "-C", "o"]));
    let before = indices(&t);
    assert_eq!(state(), PairState::BaseDeleted);
    assert_eq!(indices(&t), before);
    assert_eq!(pair_state_with(|_, _| None, &p.key_name(), BOOT), PairState::Unreadable);
}

#[test]
fn the_words_of_a_state_never_claim_a_floor_that_is_not_there() {
    assert_eq!(PairState::Kept(7).words(), (&b"Kept in the TPM at "[..], Some(7)));
    for s in [PairState::NotStarted, PairState::BaseDeleted, PairState::Unreadable] {
        let (words, floor) = s.words();
        assert!(floor.is_none() && !words.starts_with(b"Kept"), "{s:?}");
    }
}
