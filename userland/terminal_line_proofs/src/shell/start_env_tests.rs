// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The environment the Terminal hands a start, as its code wires it: HOME
//! the one variable exported at first, `export` and `env` routed, the
//! assignments before a command taken for that start alone and cleared,
//! and every start the Terminal makes given the same environment
//! (nonos_shell::start_env, proven in nonos_shell_proofs).

const NEW: &str = include_str!("../../../capsule_terminal/src/term/state/new.rs");
const RUN_LINE: &str = include_str!("../../../capsule_terminal/src/event/run_line.rs");
const TAKE: &str = include_str!("../../../capsule_terminal/src/event/assignments.rs");
const ROUTE: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/nox/route/shell.rs");
const RUN_SHELL: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/nox/run_shell.rs");
const UNSET: &str = include_str!("../../../capsule_terminal/src/command/builtin/nox/unset.rs");
const SET: &str = include_str!("../../../capsule_terminal/src/command/builtin/nox/set.rs");
const TOOL: &str = include_str!("../../../capsule_terminal/src/command/builtin/tool_spawn.rs");
const DEV: &str = include_str!("../../../capsule_terminal/src/command/builtin/dev/start.rs");
const RUN: &str = include_str!("../../../../src/userspace/tool_capsules/run.rs");
const REGISTRY: &str = include_str!("../../../../src/userspace/tool_capsules/registry.rs");
const FETCH: &str = include_str!("../../../../src/userspace/tool_capsules/model_fetch/spawn.rs");
const RELEASE: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/dev/start_release.rs");

pub(super) fn flat(src: &str) -> String {
    let code: String = src.lines().map(|l| l.split("//").next().unwrap_or("")).collect();
    code.split_whitespace().collect()
}

pub(super) fn at(code: &str, what: &str) -> usize {
    code.find(what).unwrap_or_else(|| panic!("lost `{what}`"))
}

#[test]
fn home_alone_is_exported_when_the_terminal_starts() {
    let new = flat(NEW);
    assert!(new.contains("exported:alloc::vec![alloc::vec::Vec::from(&b\"HOME\"[..])],"));
    assert!(new.contains("start_env:alloc::vec::Vec::new(),"));
}

#[test]
fn export_and_env_are_routed_and_unset_drops_the_mark() {
    assert!(flat(ROUTE).contains("(b\"export\",Shell::Export),"));
    let shell = flat(RUN_SHELL);
    assert!(shell.contains("Shell::Env=>export::list(state),"), "env lists what a start gets");
    assert!(shell.contains("Shell::Export=>export::run(state,rest),"));
    assert!(flat(UNSET).contains("state.exported.retain(|k|k.as_slice()!=name);"));
    // `set` holds a variable to the name and bounds `export` needs.
    let set = flat(SET);
    let held =
        "letheld=ifis_var_name(name){assign(&mutstate.vars,name,&value)}else{Err(NOT_A_NAME)};";
    assert!(set.contains(held) && !set.contains("state.vars.push("));
    assert!(shell.contains("Shell::Set=>set::run(state,rest),"), "a refused set fails");
}

#[test]
fn the_assignments_of_a_statement_are_taken_before_it_runs_and_cleared_after() {
    let line = flat(RUN_LINE);
    // Found on the line as typed: the alias and the expansion see the rest.
    let split = concat!(
        "let(lead,rest)=matchnonos_shell::start_lead::split(body){Ok(split)=>split,",
        "Err(why)=>{state.scrollback.push_error(why);(state.last_status,prev_status)=(1,1);",
        "continue;}};"
    );
    let split = at(&line, split);
    let alias = at(&line, "letaliased=command::alias_expand(rest,&state.aliases);");
    let take = "ifletLead::Done(held)=assignments::take(state,&lead,argv.argc==0,prev_status){";
    let take = at(&line, take);
    assert!(split < alias && alias < at(&line, "letargv=command::parse(&globbed);"));
    assert!(at(&line, "letargv=command::parse(&globbed);") < take);
    assert!(take < at(&line, "jobs::is_job_command(state,args)"), "before any start");
    let cleared = at(&line, "state.start_env.clear();outcome}");
    assert!(cleared > at(&line, "prev_status=state.last_status;}"), "after every statement");
    let code = flat(TAKE);
    assert!(at(&code, "state.start_env.clear();") < at(&code, "iflead.is_empty(){"));
    let one = "(*name,value(typed,&state.vars,status))";
    assert!(code.contains(one), "each value expands as one word");
    let kept = "letheld=ifalone{&mutstate.vars}else{&mutstate.start_env};";
    assert!(code.contains(kept), "alone they are set; before a command they are not stored");
}

#[test]
fn every_start_of_the_terminal_is_given_the_same_environment() {
    let given = "environment(&state.vars,&state.exported,&state.start_env)";
    let tool = flat(TOOL);
    assert!(at(&tool, given) < at(&tool, "mk_tool_run_env(&service,&argv,&env)"));
    // Never computed for a tool that reads no header, so it cannot hold one back.
    let skip = "letgiven=!HEADERLESS.contains(&service.as_slice());";
    assert!(at(&tool, skip) < at(&tool, given));
    assert!(tool.contains("letenv=given.then(||environment(") && tool.contains("e.and_then(held)"));
    assert!(tool.contains("letheld=|w:Vec<Vec<u8>>|words_fit(&w,&argv).map(|()|w);"), "words held");
    assert!(!tool.contains("mk_tool_run(&"), "no start without the environment");
    let dev = flat(DEV);
    assert!(at(&dev, given) < at(&dev, "start_blob(Some(dir),&env,words)"));
    assert!(dev.contains("letblob=blob(state,&root,&words)?;"));
    assert!(flat(RELEASE).contains("letblob=blob(state,&dir,&words)?;"));
    assert!(!flat(RELEASE).contains("start_blob("), "one blob for both forms");
}

/// The tools the Terminal builds no environment for are the ones the kernel
/// routes away from an embedded start, read from the kernel itself.
#[test]
fn the_tools_given_no_environment_are_those_the_kernel_gives_none() {
    let value = |src: &str, decl: &str| {
        src.split(decl).nth(1).and_then(|r| r.split('"').nth(1)).map(String::from)
    };
    let linux = value(REGISTRY, "const LINUX_TOOL: &[u8] = b").expect("LINUX_TOOL");
    let qwen = value(RUN, "const QWEN_TOOL: &[u8] = b").expect("QWEN_TOOL");
    let fetch = value(FETCH, "const TOOL: &[u8] = b").expect("model_fetch TOOL");
    let list = format!("constHEADERLESS:[&[u8];3]=[b\"{linux}\",b\"{qwen}\",b\"{fetch}\"];");
    assert!(flat(TOOL).contains(&list), "{list}");
    let named = flat(RUN);
    let embedded = at(&named, "lettool=embedded(name)?;");
    for away in [
        "returnsuper::linux_terminal::run(argv);",
        "returnsuper::model_fetch::run_for_caller(argv);",
        "returncrate::userspace::capsule_linux::run_qwen_for_caller(argv);",
    ] {
        assert!(at(&named, away) < embedded, "{away}");
    }
}
