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

//! Whether a parent may start a copy, and with what. A copy is admitted only
//! as its parent re-running itself: its measurement must be the parent
//! admitted measurement, so no parent starts the copy of another program, such as
//! an extra instance of a system service it read from the store. The copy
//! answers a service endpoint only when the parent itself holds
//! RegisterService; otherwise it runs with none. At most MAX_LIVE_COPIES
//! copies of one program are alive at once, so copies starting copies stop
//! there, inside the spawn bounds every child is held to (live children per
//! parent, depth). Pure, so kernel_proofs holds it.

use super::table::copy_caps;

/// Copies of one admitted program alive at once, wherever in the process
/// tree they sit.
pub(crate) const MAX_LIVE_COPIES: usize = 32;

/// Why a copy is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// Its measurement is that of no program admitted this boot.
    Unknown,
    /// It is an admitted program, but not the parent.
    NotSelf,
    /// The parent lacks a cap the program requires.
    MissingCap,
    /// MAX_LIVE_COPIES copies of the program are alive already.
    Limit,
}

impl Refused {
    /// What the `[CAP-DENY] copy` line says, so the log names the refusal
    /// rather than the variant; it changes no answer.
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Refused::Unknown => "its measurement is that of no program admitted this boot",
            Refused::NotSelf => "an admitted program, but not the program of the caller",
            Refused::MissingCap => "the caller lacks a cap the program requires",
            Refused::Limit => "as many copies of the program as may live are alive",
        }
    }
}

/// What a copy is started with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CopyGrant {
    pub(crate) caps: u64,
    /// Whether it registers the service endpoint of its program.
    pub(crate) endpoint: bool,
}

/// The facts of the parent, as the kernel holds them for the calling process.
pub(crate) struct Parent {
    pub(crate) measured: [u8; 32],
    pub(crate) holds: u64,
    pub(crate) registers_service: bool,
    /// Copies of the program of the parent alive now, the parent not counted.
    pub(crate) copies_alive: usize,
}

/// `copy` is the measurement of the ELF asked for; `admitted` the installed
/// and required caps the table holds for it, or None when it holds none.
pub(crate) fn admit_copy(
    parent: &Parent,
    copy: &[u8; 32],
    admitted: Option<(u64, u64)>,
) -> Result<CopyGrant, Refused> {
    let (installed, required) = admitted.ok_or(Refused::Unknown)?;
    if *copy != parent.measured {
        return Err(Refused::NotSelf);
    }
    let caps = copy_caps(installed, required, parent.holds).ok_or(Refused::MissingCap)?;
    if parent.copies_alive >= MAX_LIVE_COPIES {
        return Err(Refused::Limit);
    }
    Ok(CopyGrant { caps, endpoint: parent.registers_service })
}

/// Whether a copy may take a slot, with `attested` copies of its program
/// alive and attested and `in_flight` slots taken by spawns not yet done.
/// Taken under one lock with the count (admitted_copies/live.rs, take), so
/// two spawns at MAX_LIVE_COPIES - 1 cannot both pass: the second sees the
/// the slot of first.
pub(crate) fn take_slot(attested: usize, in_flight: usize) -> bool {
    attested + in_flight < MAX_LIVE_COPIES
}

/// Whether `name` is under the `copy.` label, or is the label itself.
pub(crate) fn is_copy_label(name: &str) -> bool {
    name == "copy" || name.starts_with("copy.")
}

/// Whether a process may be created under `name`: the label for a copy and
/// only for one, so nothing else is counted as one or reads as one.
pub(crate) fn label_admitted(name: &str, copy: bool) -> bool {
    is_copy_label(name) == copy
}
