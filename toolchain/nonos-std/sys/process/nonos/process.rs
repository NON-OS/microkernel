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

//! A running child: waiting for it, ending it, and whether it is alive.

use crate::io::{self, Write};

use super::calls::{
    errno, trap, ECHILD, ETIMEDOUT, N_MK_KILL, N_MK_PID_ALIVE, N_MK_PROC_INPUT, N_MK_WAIT, SIGKILL,
};
use super::exit::ExitStatus;
use super::relay;
use super::relay::Relay;

pub struct Process {
    pub(super) pid: u32,
    pub(super) status: Option<ExitStatus>,
    /// The threads carrying streams the kernel could not route.
    pub(super) relays: Vec<Relay>,
}

impl Process {
    pub fn id(&self) -> u32 {
        self.pid
    }

    pub fn kill(&mut self) -> io::Result<()> {
        if self.status.is_some() {
            return Ok(());
        }
        let rc = trap(N_MK_KILL, self.pid as u64, SIGKILL, 0);
        if rc < 0 && alive(self.pid) {
            return Err(errno(rc, "MkKill refused"));
        }
        Ok(())
    }

    pub(super) fn poll(&mut self, timeout_ms: u64) -> io::Result<Option<ExitStatus>> {
        if let Some(status) = self.status {
            return Ok(Some(status));
        }
        let rc = trap(N_MK_WAIT, self.pid as u64, timeout_ms, 0);
        if rc == ETIMEDOUT {
            return Ok(None);
        }
        if rc == ECHILD {
            return Err(io::const_error!(io::ErrorKind::NotFound, "no such child"));
        }
        // The exit code itself, which a program may set negative too.
        let status = ExitStatus(rc as i32);
        self.status = Some(status);
        // Everything the child wrote reaches its file before the wait
        // returns, and an error carrying it is the error of this wait.
        relay::join(&mut self.relays)?;
        let _ = io::stdout().flush();
        Ok(Some(status))
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        loop {
            if let Some(status) = self.poll(20)? {
                return Ok(status);
            }
        }
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.poll(0)
    }
}

pub(super) fn alive(pid: u32) -> bool {
    trap(N_MK_PID_ALIVE, pid as u64, 0, 0) > 0
}

pub(super) fn close_input(pid: u32) {
    let _ = trap(N_MK_PROC_INPUT, pid as u64, 0, 0);
}
