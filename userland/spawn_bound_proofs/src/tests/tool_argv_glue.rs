// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Both tool start paths take their words from `tool_words`, so no route to
//! a tool skips the header test, and the refusal is EINVAL: `spawn_with_args`,
//! `pub(super)` and called only by `spawn` of run.rs, and the model fetcher,
//! which maps the refusal through its own errno match.

const SPEC: &str = include_str!("../../../../src/userspace/tool_capsules/spec.rs");
const RUN: &str = include_str!("../../../../src/userspace/tool_capsules/run.rs");
const TERMINAL: &str = include_str!("../../../../src/userspace/tool_capsules/linux_terminal.rs");
const BOX: &str = include_str!("../../../../src/userspace/tool_capsules/linux_box.rs");
const FETCH: &str = include_str!("../../../../src/userspace/tool_capsules/model_fetch/refusal.rs");
const FETCH_SPAWN: &str =
    include_str!("../../../../src/userspace/tool_capsules/model_fetch/spawn.rs");
const ERRNOS: &str = include_str!("../../../../src/syscall/microkernel/errnos.rs");

fn flat(src: &str) -> String {
    let code: String = src.lines().map(|l| l.split("//").next().unwrap_or("")).collect();
    code.split_whitespace().collect()
}

#[test]
fn spawn_with_args_takes_its_words_from_the_header_test() {
    let run = flat(RUN);
    let fun = run.find("fnspawn(").expect("run.rs lost spawn");
    let body = &run[fun..];
    let test = "letwords=super::tool_argv::tool_words(argv).map_err(|_|ERRNO_INVAL)?;";
    let at = body.find(test).expect("spawn lost the header test");
    let fits = "if!env.fits_with(&words){returnErr(EnvRefused::TooBig.errno());}";
    let fits = body.find(fits).expect("spawn lost the bound on the words");
    let spawn = "tool.spawn_with_args(env.start_words(words),by)";
    let spawn = body.find(spawn).expect("spawn lost the kernel header");
    assert!(at < fits && fits < spawn, "the test and the bound come before the spawn");
    assert_eq!(run.matches("tool_words(").count(), 1);
    assert!(!flat(SPEC).contains("tool_words(") && !flat(SPEC).contains(".split("));
}

#[test]
fn every_tool_start_takes_its_words_from_tool_words() {
    let run = flat(RUN);
    assert_eq!(run.matches(".spawn_with_args(").count(), 1, "run.rs spawn only");
    assert!(flat(SPEC).contains("pub(super)fnspawn_with_args("), "no wider caller");
    assert!(run
        .contains("fnspawn(tool:&super::spec::ToolCapsule,argv:&[u8],env:StartEnv,by:StartedBy,)"));
    let fetch = flat(FETCH_SPAWN);
    let test = concat!(
        "letwords=super::super::tool_argv::tool_words(argv)",
        ".map_err(|_|super::refusal::errno(SpawnError::StartHeader))?;"
    );
    let at = fetch.find(test).expect("the fetcher lost the header test");
    let spawn = fetch.find("spawn_verified_with_argv(").expect("the fetcher lost its spawn");
    assert!(at < spawn, "the test comes before the spawn");
    assert_eq!(fetch.matches("tool_words(").count(), 1);
    assert!(!fetch.contains(".split("), "no second split of the blob in the fetcher");
}

#[test]
fn the_refusal_is_einval() {
    let errno = flat(TERMINAL);
    let arm = errno
        .find("SpawnError::StartHeader|SpawnError::Argv=>ERRNO_INVAL,")
        .expect("no EINVAL arm");
    assert!(arm < errno.find("_=>ERRNO_ACCES,").unwrap_or(0));
    let fetch = flat(FETCH);
    let arm = fetch.find("SpawnError::StartHeader|SpawnError::Argv=>ERRNO_INVAL,");
    let arm = arm.expect("no fetcher arm");
    assert!(arm < fetch.find("_=>ERRNO_NOMEM,").unwrap_or(0), "not the ENOMEM wildcard");
    assert!(ERRNOS.contains("pub const ERRNO_INVAL: i64 = -22;"));
}

#[test]
fn the_linux_terminal_reads_its_words_as_text() {
    let terminal = flat(TERMINAL);
    let words = "letargv=crate::process::core::argv_text::text_words(&raw).ok_or(ERRNO_INVAL)?;";
    assert!(terminal.contains(words), "the terminal lost its text words");
    for src in [TERMINAL, RUN, FETCH_SPAWN] {
        assert!(!src.contains("from_utf8_lossy"), "a word rewritten past its bound");
    }
}

#[test]
fn the_linux_routes_hold_their_words_to_the_bound_as_e2big() {
    let bound = "if!crate::process::core::argv_bound::fits(&";
    let terminal = "argv){returnErr(TooBig.errno());}";
    let boxed = "words){returnErr(crate::process::core::start_env::EnvRefused::TooBig.errno());}";
    for (src, words, check, spawn) in [
        (TERMINAL, "text_words(&raw).ok_or(ERRNO_INVAL)?;", terminal, "spawn_terminal(argv)"),
        (BOX, "box_words(&raw).ok_or(ERRNO_INVAL)?;", boxed, "spawn_box(words)"),
    ] {
        let code = flat(src);
        let at = code.find(&format!("{bound}{check}")).expect("no E2BIG word bound");
        assert!(code.find(words).is_some_and(|w| w < at), "held before its words are read");
        assert!(code.find(spawn).is_some_and(|s| at < s), "held after the spawn");
    }
    assert!(flat(TERMINAL).contains("usecrate::process::core::start_env::EnvRefused::TooBig;"));
}
