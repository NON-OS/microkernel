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

//! Where a fault goes on x86_64, through the handlers of
//! src/interrupts/handlers/exceptions that the IDT every CPU loads points
//! at, read from the source as it ships. A fault a program takes in user
//! mode, on a good stack or a bad one, ends the thread group of the thread
//! that took it, by `end_group_on_exception` with the signal of its kind;
//! the call names no process, so it can end no other. A fault in the kernel
//! goes to the panic path.

use std::path::{Path, PathBuf};

const DIR: &str = "../../src/interrupts/handlers/exceptions";

/// Each handler with a user-mode branch, the signal it ends the program
/// with, and whether its kernel branch goes to the panic path. A
/// breakpoint in the kernel is logged and returns.
const ENDS: [(&str, &str, bool); 15] = [
    ("alignment.rs", "SIGBUS", true),
    ("bound.rs", "SIGSEGV", true),
    ("breakpoint.rs", "SIGTRAP", false),
    ("debug/finish.rs", "SIGTRAP", true),
    ("device/handle_fpu_emulation.rs", "SIGILL", true),
    ("device/handle_missing_fpu.rs", "SIGILL", true),
    ("divide.rs", "SIGFPE", true),
    ("floating_point/finish.rs", "SIGFPE", true),
    ("gpf.rs", "SIGSEGV", true),
    ("opcode.rs", "SIGILL", true),
    ("overflow.rs", "SIGFPE", true),
    ("page_fault.rs", "SIGSEGV", true),
    ("segment.rs", "SIGSEGV", true),
    ("stack.rs", "SIGSEGV", true),
    ("virtualization.rs", "SIGBUS", true),
];

const END: &str = "crate::process::exit::end_group_on_exception(crate::process::signal::";

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(DIR)
}

/// The code of a file, line comments dropped.
fn code(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .map(|l| l.split_once("//").map_or(l, |(c, _)| c))
        .collect::<Vec<_>>()
        .join("\n")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a source dir") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The signals `src` ends a program with.
fn signals(src: &str) -> Vec<&str> {
    let mut out: Vec<&str> = src
        .match_indices(END)
        .map(|(at, _)| {
            let rest = &src[at + END.len()..];
            &rest[..rest
                .find(|c: char| c != '_' && !c.is_ascii_alphanumeric())
                .unwrap_or(rest.len())]
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The fns of `src` by name, each with its body.
fn fns(src: &str) -> Vec<(String, bool, String)> {
    let mut out = Vec::new();
    for (at, _) in src.match_indices("fn ") {
        if at > 0 && src.as_bytes()[at - 1].is_ascii_alphanumeric() {
            continue;
        }
        let rest = &src[at + 3..];
        let name_end = rest.find(|c: char| c != '_' && !c.is_ascii_alphanumeric()).unwrap_or(0);
        let Some(open) = rest.find('{') else { continue };
        if !rest[name_end..].starts_with('(') && !rest[name_end..].starts_with('<') {
            continue;
        }
        let mut depth = 0usize;
        let mut close = open;
        for (i, c) in rest[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = open + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let before = src[..at].trim_end();
        let public = ["pub", "pub(crate)", "pub(super)"].iter().any(|v| before.ends_with(v));
        out.push((rest[..name_end].to_string(), public, rest[open..=close].to_string()));
    }
    out
}

/// Whether `body` calls the local fn `name`, not a method or a path of
/// that name.
fn calls(body: &str, name: &str) -> bool {
    body.match_indices(&format!("{name}(")).any(|(at, _)| {
        at == 0 || {
            let b = body.as_bytes()[at - 1];
            !(b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b':')
        }
    })
}

/// The fns of `src` an entry of the file, a `pub` fn, reaches.
fn reached(src: &str) -> Vec<String> {
    let all = fns(src);
    let mut seen: Vec<String> = all.iter().filter(|f| f.1).map(|f| f.0.clone()).collect();
    let mut i = 0;
    while i < seen.len() {
        let body = all.iter().find(|f| f.0 == seen[i]).map(|f| f.2.clone()).unwrap_or_default();
        for (name, _, _) in &all {
            if !seen.contains(name) && calls(&body, name) {
                seen.push(name.clone());
            }
        }
        i += 1;
    }
    seen
}

#[test]
fn every_handler_with_a_user_branch_is_held_here() {
    let mut files = Vec::new();
    walk(&dir(), &mut files);
    let mut user: Vec<String> = files
        .iter()
        .filter(|f| code(f).contains("is_user_mode()") && !f.ends_with("context.rs"))
        .map(|f| f.strip_prefix(dir()).expect("under the dir").display().to_string())
        .collect();
    user.sort();
    let held: Vec<String> = ENDS.iter().map(|(f, _, _)| f.to_string()).collect();
    assert_eq!(user, held);
}

#[test]
fn a_fault_in_user_mode_ends_the_program_with_the_signal_of_its_kind() {
    for (file, signal, _) in ENDS {
        let src = code(&dir().join(file));
        assert_eq!(signals(&src), [signal], "{file}");
        for other in
            ["end_group_on_exit(", "end_group_on_fault(", "exit_and_yield(", "kill_process("]
        {
            assert!(!src.contains(other), "{file} ends a program by {other} alone");
        }
    }
}

#[test]
fn a_fault_in_the_kernel_goes_to_the_panic_path() {
    for (file, _, panics) in ENDS {
        let src = code(&dir().join(file));
        assert_eq!(src.contains("crate::boot::panic::fatal();"), panics, "{file}");
    }
}

#[test]
fn the_end_takes_the_group_of_the_thread_that_trapped() {
    let src =
        code(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/process/exit/group_exit.rs"));
    let flat: String = src.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(
        flat.contains("pubfnend_group_on_exception(signo:u8,guest_code:i32)->!{end_group(signoasi32+128,true,guest_code)}"),
        "the exception end names no process and ends by signal with 128 + signo"
    );
    let fault =
        code(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/process/exit/fault_group.rs"));
    let body = &fault[fault.find("pub(super) fn end_group(").expect("end_group")..];
    assert!(
        body.find("crate::process::current_pid()").expect("the thread that trapped")
            < body.find("teardown(").expect("the teardown"),
        "the group is the one of the current thread"
    );
}

#[test]
fn every_end_of_a_program_is_reached_from_the_entry_of_its_handler() {
    for (file, _, _) in ENDS {
        let src = code(&dir().join(file));
        let live = reached(&src);
        let ending: Vec<String> =
            fns(&src).into_iter().filter(|f| f.2.contains(END)).map(|f| f.0).collect();
        assert!(!ending.is_empty(), "{file} has an end");
        for name in ending {
            assert!(live.contains(&name), "{file}: {name} ends the program and no entry calls it");
        }
    }
}

#[test]
fn the_reader_follows_calls_and_not_methods() {
    let src = "pub fn handle(c: u8) { if c == 3 { ends(c) } else { x.ends(c) } }\n\
               fn ends(c: u8) -> ! { loop {} }\nfn stray() { ends(1) }";
    let live = reached(src);
    assert_eq!(live, ["handle", "ends"]);
    assert!(!calls("x.ends(1); a::ends(2)", "ends"));
}

#[test]
fn the_reader_takes_each_signal_once_and_passes_over_a_comment() {
    let planted = format!(
        "fn a() -> ! {{ {END}SIGSEGV, -11) }}\n// {END}SIGKILL, 9)\nfn b() -> ! {{ {END}SIGSEGV, -12) }}"
    );
    let kept: String = planted
        .lines()
        .map(|l| l.split_once("//").map_or(l, |(c, _)| c))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(signals(&kept), ["SIGSEGV"]);
}
