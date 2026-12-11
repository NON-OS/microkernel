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

//! Whether MkCapCheck answers about `target` (NKA-2026-005). It used to
//! answer any valid caller about any pid, so a capsule could map the
//! capabilities of every process, which ProcStat redacts. It now answers a
//! caller about its own thread group, about a process it has heard from
//! (a server gating the sender of a request), or for a caller that holds
//! AttestRead or ProcessControl, the callers ProcStat shows unredacted.

pub(crate) struct Facts {
    pub(crate) same_group: bool,
    pub(crate) heard_from: bool,
    pub(crate) unredacted: bool,
}

pub(crate) fn may_check(f: &Facts) -> bool {
    f.same_group || f.heard_from || f.unredacted
}
