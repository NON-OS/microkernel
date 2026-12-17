// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! drive/link.rs with ld.lld linked in, run on the build machine: a link
//! that works, one with an undefined symbol and one of a corrupt object,
//! each answered in this process, which goes on after each.

extern crate rustc_codegen_ssa;

#[path = "../drive/link.rs"]
mod link;
#[path = "../drive/link_args.rs"]
mod link_args;

use std::process::Command;

fn main() {
    let dir = std::env::args().nth(1).expect("the directory of the objects");
    link::install();
    let Some(hook) = rustc_codegen_ssa::back::link::LINK_IN_PROCESS.get() else {
        println!("no hook");
        return;
    };
    for case in ["start", "undefined", "corrupt", "start"] {
        let mut cmd = Command::new("rust-lld");
        cmd.args(["-flavor", "gnu", "-o"])
            .arg(format!("{dir}/{case}.out"))
            .arg(format!("{dir}/{case}.o"));
        match hook(&cmd) {
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr);
                println!("{case}: {:?} {}", out.status.code(), err.lines().next().unwrap_or(""));
            }
            Err(e) => println!("{case}: refused {e}"),
        }
    }
}
