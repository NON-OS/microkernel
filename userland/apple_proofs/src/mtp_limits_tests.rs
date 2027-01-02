// NONOS Operating System (AGPL-3.0-or-later)
//! A start of MTP is given the time Linux gives one: a second each for its
//! endpoints, its own power state and that of this side.

use crate::apple::coproc_memory::CoprocMemory;
use crate::apple::mtp_bring_up::{BringUp, BringUpError, Came};
use crate::asc_mailbox_tests::Model;
use crate::coproc_memory_tests::{Frames, Space, WINDOW};

const SECOND: u64 = 1_000_000_000;

#[test]
fn a_silent_mtp_is_given_the_three_seconds_of_linux() {
    let model = Model::new(16);
    let mut m = CoprocMemory::new(Space::default(), Frames::default(), WINDOW).unwrap();
    let waking = match BringUp::wake(&model, 0).step(&mut m, 3 * SECOND - 1) {
        Ok(Came::Waking(w)) => w,
        _ => panic!("given up too soon"),
    };
    let end = waking.step(&mut m, 3 * SECOND).err().map(|f| f.why);
    assert_eq!(end, Some(BringUpError::Timeout));
}
