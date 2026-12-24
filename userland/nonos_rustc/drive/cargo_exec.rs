// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rustc cargo runs, in this process (ADR 0006, cargo page): each
//! compile command through the `Executor`, and each probe, the commands
//! cargo runs outside it, through the hook of patch 0005; each run by
//! cargo_rustc.rs, and what it wrote handed back to cargo as from a child.

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::{ExitStatus, Output};

use cargo::core::compiler::{CompileMode, Executor};
use cargo::core::{PackageId, Target};
use cargo::CargoResult;
use cargo_util::ProcessBuilder;

use crate::cargo_rustc::{refused, run, utf8, RUSTC};
use crate::confine;

/// The hook of patch 0005: a probe of rustc answered in this process, any
/// other command refused.
pub fn probe(cmd: &ProcessBuilder) -> CargoResult<Output> {
    let Some(rustc) = RUSTC.get() else { return refused("a probe before cargo was set up") };
    let args = cmd.get_args().map(|a| utf8(a)).collect::<CargoResult<Vec<String>>>()?;
    if !confine::probe(&args) {
        return refused(&format!("{}: not a probe of rustc (EPERM)", args.join(" ")));
    }
    let (code, written) = run(&rustc, cmd)?;
    let status = ExitStatus::from_raw((code & 0xff) << 8);
    Ok(Output { status, stdout: written.stdout, stderr: written.stderr })
}

/// Each line of `bytes` handed to `to`.
fn replay(bytes: &[u8], to: &mut dyn FnMut(&str) -> CargoResult<()>) -> CargoResult<()> {
    String::from_utf8_lossy(bytes).lines().try_for_each(to)
}

pub struct InProcess;

impl Executor for InProcess {
    fn exec(
        &self,
        cmd: &ProcessBuilder,
        _id: PackageId,
        _target: &Target,
        _mode: CompileMode,
        on_stdout_line: &mut dyn FnMut(&str) -> CargoResult<()>,
        on_stderr_line: &mut dyn FnMut(&str) -> CargoResult<()>,
    ) -> CargoResult<()> {
        let Some(rustc) = RUSTC.get() else { return refused("a compile before cargo was set up") };
        let (code, written) = run(&rustc, cmd)?;
        replay(&written.stdout, on_stdout_line)?;
        replay(&written.stderr, on_stderr_line)?;
        match code {
            0 => Ok(()),
            _ => Err(io::Error::other(format!("rustc exited {code}")).into()),
        }
    }
}
