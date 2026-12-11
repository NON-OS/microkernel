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

//! Command::output and the read of both output pipes to their ends.

use crate::io;

use super::calls::pause;
use super::command::Command;
use super::exit::ExitStatus;
use super::pipe::{ChildPipe, Fill};
use super::stdio::Stdio;

pub fn output(cmd: &mut Command) -> io::Result<(ExitStatus, Vec<u8>, Vec<u8>)> {
    let (mut process, mut pipes) = cmd.spawn(Stdio::MakePipe, false)?;
    drop(pipes.stdin.take());
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    match (pipes.stdout.take(), pipes.stderr.take()) {
        (Some(out), Some(err)) => read_output(out, &mut stdout, err, &mut stderr)?,
        (Some(mut out), None) => {
            out.read_to_end(&mut stdout)?;
        }
        (None, Some(mut err)) => {
            err.read_to_end(&mut stderr)?;
        }
        (None, None) => {}
    }
    let status = process.wait()?;
    Ok((status, stdout, stderr))
}

/// Both output pipes of a child to their ends, taking from whichever has
/// bytes. Reading one to its end first would leave the child blocked on the
/// other once that filled, and the read waiting on a child that never ends.
pub fn read_output(
    mut out: ChildPipe,
    stdout: &mut Vec<u8>,
    mut err: ChildPipe,
    stderr: &mut Vec<u8>,
) -> io::Result<()> {
    let (mut out_done, mut err_done) = (false, false);
    while !(out_done && err_done) {
        let mut moved = false;
        for (pipe, into, done) in
            [(&mut out, &mut *stdout, &mut out_done), (&mut err, &mut *stderr, &mut err_done)]
        {
            if *done {
                continue;
            }
            match pipe.fill() {
                Fill::Ready => {
                    pipe.take_all(into);
                    moved = true;
                }
                Fill::Done => *done = true,
                Fill::Pending => {}
            }
        }
        if !moved && !(out_done && err_done) {
            pause();
        }
    }
    Ok(())
}
