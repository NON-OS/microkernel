// NONOS Operating System (AGPL-3.0-or-later)
//! The device addresses MTP is given: the range of the tree when the DARTs
//! reach all of it, and no address of it otherwise; and a run comes from the
//! range and is mapped there.

use crate::apple::coproc_memory::{CoprocMemory, RUN};
use crate::apple::mtp_range::{window, Window};
use crate::coproc_memory_tests::{Frames, Space};

/// `vm-base` and `vm-size` of the DART of MTP on the M5 (macOS 26.7.3).
const M5: (u64, u64) = (0x100_0000_4000, 0xffff_0000);

#[test]
fn the_range_of_the_tree_is_taken_whole_or_not_at_all() {
    let end = M5.0 + M5.1;
    for reach in [end, 1 << 41, 1 << 42] {
        assert_eq!(window(Some(M5), reach), Window::Told(M5.0, end));
    }
    for reach in [end - 1, 1 << 40, 1 << 36, 1 << 32] {
        assert_eq!(window(Some(M5), reach), Window::Short(0x10c_4000, reach));
    }
    for reach in [1 << 32, 1 << 42] {
        assert_eq!(window(None, reach).bounds(), (0, reach));
        assert_eq!(window(Some((u64::MAX, 2)), reach), Window::Short(0x10c_4000, reach));
    }
}

#[test]
fn a_run_comes_from_the_range_and_never_from_the_firmware() {
    for (reach, first) in [(1 << 42, M5.0), (1 << 36, 0x10c_4000)] {
        let bounds = window(Some(M5), reach).bounds();
        let mut memory = CoprocMemory::new(Space::default(), Frames::default(), bounds).unwrap();
        assert_eq!(memory.lend(&[1; 5]), Some(first));
        assert_eq!(memory.lend(&[2; 5]), Some(first + RUN));
    }
    let bounds = window(Some(M5), 1 << 20).bounds();
    assert!(CoprocMemory::new(Space::default(), Frames::default(), bounds).is_none());
}

#[test]
fn each_window_has_words_of_its_own() {
    let words = [window(Some(M5), 1 << 42), window(Some(M5), 1 << 36), window(None, 1 << 36)]
        .map(Window::words);
    assert!(words[0] != words[1] && words[1] != words[2] && words[0] != words[2]);
}
