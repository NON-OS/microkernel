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

//! What a frame of direct scanout does (direct_rule.rs picks the buffer):
//! what a driver's refusal means for the frames after it, and whether a
//! frame scans a buffer out, sends nothing, or composes.

/// What a driver's refusal of SCANOUT means for the next frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Never again from this driver: no IOMMU confines the device, or the
    /// op is not served.
    Driver,
    /// Not this buffer: its owner did not let the driver read it, or it
    /// does not fit the plane.
    Buffer,
    /// Not now: a stale primary, a flip that timed out. Asked again later.
    Frame,
}

pub fn refusal(errno: i32) -> Refusal {
    use nonos_gfx_wire::errno::{EINVAL, ENODEV, ENOSYS, EPERM};
    match errno {
        ENODEV | ENOSYS => Refusal::Driver,
        EPERM | EINVAL => Refusal::Buffer,
        _ => Refusal::Frame,
    }
}

/// What a frame does: scan `want` out, or compose; and whether the whole
/// screen must be composed because the plane showed a client's buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Send SCANOUT for this buffer (a new one, or the band changed).
    Scan(u64),
    /// The plane already shows it and nothing changed: nothing to send.
    Idle,
    /// Compose the damage; `whole` when the plane must come back to the
    /// primary, which then needs every pixel.
    Compose { whole: bool },
}

/// `plane`: the client buffer the plane shows now, by the driver's last
/// answer. `damaged`: this frame has damage (a present, the band).
pub fn way(want: Option<u64>, plane: Option<u64>, damaged: bool) -> Way {
    match (want, plane) {
        (Some(w), Some(p)) if w == p && !damaged => Way::Idle,
        (Some(w), _) => Way::Scan(w),
        (None, p) => Way::Compose { whole: p.is_some() },
    }
}
