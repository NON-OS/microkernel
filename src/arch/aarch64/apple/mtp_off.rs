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

//! Why MTP is off, or stands still past the step it reached (mtp_state.rs):
//! one reason for each code of mtp_state_words.rs.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Off {
    Tree,
    /// The first stage could not read MTP in the tree it was given.
    Unread,
    /// The first stage kept no DART for it.
    NoDart,
    /// The tree of a stage that does not hand over the ASC window.
    NoAsc,
    NoDomain,
    Attach,
    /// Its DART is not in service.
    NoUnit,
    /// Firmware locked its DART, so the kernel sets no stream of it.
    Locked,
    /// Its DART does not have the stream.
    NoStream,
    /// Its DART did not finish a flush, or firmware locked it since.
    Unit,
    NoMemory,
    Windows,
    NothingThere,
    Timeout,
    /// The run bit it was started by reads clear again.
    NotRun,
    Idle,
    /// It was found running and did not answer the wake.
    Asleep,
    /// It reported a power state of its own that is not on.
    IopPower,
    /// It did not answer the power state of this side.
    ApSilent,
    /// It answered another than the one it was told.
    ApPower,
    /// Its DART stopped it at the addresses its firmware is linked at.
    OwnFirmware,
    /// Its DART stopped it on a stream that is not the one attached.
    OtherStream,
    /// Its DART stopped it at an address nothing was given at.
    NotGiven,
    /// Its DART stopped it for another reason than an address without an entry.
    NotLet,
    Crashed,
    /// A buffer it asked for could not be had.
    Buffer,
    /// It said what RTKit does not say then.
    Refused,
    /// Its RTKit speaks no version this side does.
    Version,
    /// A message of its application before RTKit ran.
    Early,
    Transport,
}
