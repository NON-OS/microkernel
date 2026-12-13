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

//! The start rule (ADR 0006, the routes page): one pure answer for every
//! start a process asks for, by the form it names and the record of the
//! process it is asked about. A rooted subject is refused in every form but
//! the tool form, and the tool form is admitted only to a rooted tool a
//! caller started, holding LocalSign and ProcessSpawn, each by its bit. The
//! kernel asks it through start_check.rs.

/// The start a call names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// The tool form of `MkProcSpawn` (TOOL_FORM).
    Tool,
    /// The release form of `MkProcSpawn` (RELEASE_FORM).
    Release,
    /// A copy of a program already admitted: no certificate, manifest or trailer.
    Copy,
    /// A program this machine built: no certificate, a manifest or a trailer.
    Local,
    /// A signed program, its certificate given.
    Signed,
    /// `MkCapsuleLoad`, asked of the process the load is attributed to.
    Load,
    /// `MkToolRun`.
    ToolRun,
}

impl Form {
    /// The name the refusal line gives the form.
    pub const fn name(self) -> &'static str {
        match self {
            Form::Tool => "tool",
            Form::Release => "release",
            Form::Copy => "copy",
            Form::Local => "local",
            Form::Signed => "signed",
            Form::Load => "load",
            Form::ToolRun => "tool-run",
        }
    }
}

/// Who asked for a tool start: a caller through `MkToolRun`, or the kernel,
/// for the boot self-test of init alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StartedBy {
    Caller,
    Kernel,
}

/// LocalSign and ProcessSpawn, the bits of capabilities/types/defs.rs.
pub const LOCAL_SIGN: u64 = 1 << 33;
pub const PROCESS_SPAWN: u64 = 1 << 44;

/// Whether `caps` hold LocalSign and ProcessSpawn, each tested by its bit.
pub fn holds_both(caps: u64) -> bool {
    caps & LOCAL_SIGN != 0 && caps & PROCESS_SPAWN != 0
}

/// A start the rule refuses: EPERM at every call site.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Deny;

/// Whether a start of `form` is admitted for a subject that is `rooted`,
/// carries the tool mark `tool`, was started by `started_by` and holds
/// `caps`. The tool form takes the tool column alone; every other form
/// takes the root alone.
pub fn admits(
    form: Form,
    rooted: bool,
    tool: bool,
    started_by: Option<StartedBy>,
    caps: u64,
) -> Result<(), Deny> {
    if form == Form::Tool {
        let by_caller = started_by == Some(StartedBy::Caller);
        if rooted && tool && by_caller && holds_both(caps) {
            return Ok(());
        }
        return Err(Deny);
    }
    if rooted {
        return Err(Deny);
    }
    Ok(())
}
