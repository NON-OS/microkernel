// NONOS Operating System (AGPL-3.0-or-later)
//! The hwcap words of the kernel in a start header: put right after the magic in
//! lowercase hex with no prefix, the hwcap of the parent and hwcap2 words
//! dropped from the header but not from the argv of the program after it, and an
//! argv without the header, or with no end to it, left as it is.

use crate::apple::start_words::{put, END, MAGIC};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn the_kernels_words_follow_the_magic() {
    let mut w = words(&[MAGIC, "cwd=/home", END, "prog", "-x"]);
    put(&mut w, (0x3fbf_f7fb, 0x1_8008_e181));
    assert_eq!(
        w,
        words(&[MAGIC, "hwcap=3fbff7fb", "hwcap2=18008e181", "cwd=/home", END, "prog", "-x"])
    );
}

#[test]
fn a_parents_words_are_dropped_from_the_header_only() {
    let mut w =
        words(&[MAGIC, "hwcap=ffffffff", "cwd=/", "hwcap2=ff", "env=A=1", END, "prog", "hwcap=1"]);
    put(&mut w, (1, 0));
    assert_eq!(
        w,
        words(&[MAGIC, "hwcap=1", "hwcap2=0", "cwd=/", "env=A=1", END, "prog", "hwcap=1"])
    );
}

#[test]
fn an_argv_without_the_header_is_left_alone() {
    for list in [&["prog", "hwcap=1"][..], &[][..], &["\u{1}nonos-start/2", END][..]] {
        let mut w = words(list);
        put(&mut w, (1, 2));
        assert_eq!(w, words(list));
    }
}

#[test]
fn a_header_with_no_end_word_is_plain_arguments_and_left_alone() {
    let mut w = words(&[MAGIC, "hwcap=9", "cwd=/"]);
    put(&mut w, (5, 6));
    assert_eq!(w, words(&[MAGIC, "hwcap=9", "cwd=/"]));
}
