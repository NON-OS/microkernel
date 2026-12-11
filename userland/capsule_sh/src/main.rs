// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! sh: the shell a C program popen and system start, as /bin/sh. It runs
//! the command language of the Terminal (nonos_shell headless session): its
//! builtins, `;`, `&&`, `||`, `if`, `for`, `while` and `read`, and no other
//! program, which NONOS starts only signed. A development test: libc-test
//! functional/popen runs `sh -c "echo hello"` (release row O-R2).
//!
//!   sh -c COMMAND [NAME [ARG...]]
//!   sh               the script from standard input, a line at a time

mod host;
mod run;

use nonos_shell::session::Session;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("-c") => match args.get(1) {
            Some(cmd) => run::script(cmd.as_bytes(), &mut host::Out, &mut host::Std),
            None => usage(),
        },
        None => from_input(),
        Some(_) => usage(),
    };
    std::process::exit(code);
}

fn from_input() -> i32 {
    let mut s = Session::default();
    while let Some(text) = nonos_shell::host::Host::read_line(&mut host::Std) {
        if let Some(code) = run::line(&mut s, &text, &mut host::Out, &mut host::Std) {
            return code;
        }
    }
    s.last_status
}

fn usage() -> i32 {
    eprintln!("usage: sh -c COMMAND, or sh with the script on standard input");
    2
}

#[cfg(test)]
mod tests;
