// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A tool start with an environment is held to the word bound of the kernel
//! before the call (`nonos_shell::start_words`), the header and the hwcap
//! words counted, and says why with `ENV_REFUSED`.

use nonos_shell::start_env::{ENV_REFUSED, ENV_VARS_MAX};
use nonos_shell::start_words::{words_fit, ARGV_WORDS_MAX};

fn env(n: usize) -> Vec<Vec<u8>> {
    (0..n).map(|i| format!("V{i}=1").into_bytes()).collect()
}

fn argv(words: usize) -> Vec<u8> {
    vec![b"w".as_slice(); words].join(&0)
}

#[test]
fn a_full_environment_leaves_the_words_the_kernel_leaves() {
    // The magic, the closing word and the two hwcap words beside the variables.
    let room = ARGV_WORDS_MAX - 4 - ENV_VARS_MAX;
    assert_eq!(room, 764);
    assert_eq!(words_fit(&env(ENV_VARS_MAX), &argv(room)), Ok(()));
    assert_eq!(words_fit(&env(ENV_VARS_MAX), &argv(room + 1)), Err(ENV_REFUSED));
    assert_eq!(words_fit(&env(1), &argv(ARGV_WORDS_MAX - 5)), Ok(()));
    assert_eq!(words_fit(&env(1), &argv(ARGV_WORDS_MAX - 4)), Err(ENV_REFUSED));
}

#[test]
fn empty_arguments_are_no_words_and_no_environment_is_no_header() {
    let mut gaps = argv(ARGV_WORDS_MAX - 5);
    gaps.extend_from_slice(&[0, 0, 0]);
    assert_eq!(words_fit(&env(1), &gaps), Ok(()), "an empty argument is dropped");
    assert_eq!(words_fit(&[], &argv(2 * ARGV_WORDS_MAX)), Ok(()), "the kernel holds these");
}
