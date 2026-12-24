// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where the environment rule is held (process/core/start_env.rs): MkToolRun
//! copies the environment once and parses it before any start, the header
//! of a caller is parsed wherever MkProcSpawn and the capsule load turn args
//! into an argv, and the kernel keeps no environment of its own.

const TOOL_RUN: &str = include_str!("../../../../src/syscall/microkernel/tool_run.rs");
const DISPATCH: &str = include_str!("../../../../src/syscall/microkernel/dispatch/process.rs");
const CHILD: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs");
const COPY: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs"
);
const LOCAL: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs"
);
const ARGS: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/args.rs");
const SPAWN: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs");
const PROC_ERRNO: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/errno.rs");
const LOAD_ERRNO: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/errno.rs");
const PCB: &str = include_str!("../../../../src/process/core/pcb.rs");
const BUILD_PCB: &str = include_str!("../../../../src/process/core/table/build_pcb.rs");

fn flat(src: &str) -> String {
    let code: String = src.lines().map(|l| l.split("//").next().unwrap_or("")).collect();
    code.split_whitespace().collect()
}

fn at(code: &str, what: &str) -> usize {
    code.find(what).unwrap_or_else(|| panic!("lost `{what}`"))
}

#[test]
fn mk_tool_run_copies_the_environment_once_and_parses_it_before_the_start() {
    let code = flat(TOOL_RUN);
    assert_eq!(code.matches("read_user_bytes(env_ptr,len)").count(), 1, "one copy");
    let copied = at(&code, "letblob=read_user_bytes(env_ptr,len)");
    let parsed = at(&code, "StartEnv::parse(&blob).map_err(EnvRefused::errno)");
    assert!(copied < parsed && code.matches("StartEnv::parse(").count() == 1);
    assert!(at(&code, "iflen>ENV_BYTES_MAX{returnErr(EnvRefused::TooBig.errno());}") < copied);
    let env = at(&code, "letenv=matchstart_env(env_ptr,env_len){");
    let fits = at(&code, "if!env.fits_beside(alen){returnEnvRefused::TooBig.errno();}");
    let run = at(&code, "tool_capsules::run_named(&name,&argv,env)");
    assert!(env < fits && fits < run, "parsed and fitted before the start");
    assert!(flat(DISPATCH).contains("SYS_TOOL_RUN=>sys_tool_run(a.a0,a.a1,a.a2,a.a3,a.a4,a.a5),"));
}

#[test]
fn every_args_to_argv_of_a_start_parses_the_header() {
    let exact = flat(CHILD);
    let made = at(&exact, "pub(super)fnexact_argv(args:&[u8])->Result<");
    let big =
        "lettoo_big=LoadError::StartEnv(crate::process::core::start_env::EnvRefused::TooBig);";
    assert!(made < at(&exact, big), "past the words E2BIG, as Linux and cargo read it");
    let raw = at(
        &exact,
        "letraw=crate::process::core::argv_text::split_words(args,true).ok_or(too_big)?;",
    );
    let parsed = at(&exact, "StartEnv::of_header(&raw).map_err(LoadError::StartEnv)?;");
    let text =
        at(&exact, "crate::process::core::argv_text::text_words(&raw).ok_or(LoadError::Args)");
    assert!(made < raw && raw < parsed && parsed < text, "the bytes as sent, then as text");
    assert!(exact.contains("Some(exact_argv(args)?)"));
    assert!(flat(COPY).contains("argv:super::child::exact_argv(args)?,"));
    assert!(flat(LOCAL).contains("argv:super::child::exact_argv(args)?,"));
    let load = flat(ARGS);
    let raw = at(
        &load,
        "letraw=split_words(args,false).ok_or(LoadError::StartEnv(EnvRefused::TooBig))?;",
    );
    let parsed = at(&load, "StartEnv::of_header(&raw).map_err(LoadError::StartEnv)?;");
    assert!(raw < parsed, "the words counted before they are read");
    assert!(parsed < at(&load, "letwords=text_words(&raw).ok_or(LoadError::Args)?;"));
    for lossy in [CHILD, ARGS] {
        assert!(!lossy.contains("from_utf8_lossy"), "a word rewritten past its bound");
    }
    assert!(flat(SPAWN).contains("letargv=super::args::argv_of(args)?;"));
    for errno in [LOAD_ERRNO, PROC_ERRNO] {
        let code = flat(errno);
        assert!(code.contains("LoadError::StartEnv(refused)=>refused.errno(),"), "one source");
        assert!(!code.contains("-7;") && !code.contains("EnvRefused::"), "no second errno");
    }
}

#[test]
fn the_kernel_keeps_no_environment_of_its_own() {
    // The argv is the one list of strings a process holds, whatever a second
    // one would be named.
    assert_eq!(PCB.matches("Vec<String>").count(), 1, "pcb.rs holds a second list");
    assert!(PCB.contains("    pub argv: Mutex<Vec<String>>,\n"));
    assert_eq!(BUILD_PCB.matches("Mutex::new(Vec::new())").count(), 1, "build_pcb.rs fills two");
    assert!(BUILD_PCB.contains("argv: spin::Mutex::new(Vec::new()),"));
}
