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

//! A firmware event turned off because it fired without end, in words a
//! person reads, said after the counted line the tools read
//! (`sci_parts::said`). An event a driver armed to wake its device says
//! which device stops waking on its own; any other says that what it
//! reports goes unseen. Each is said once: an event past the storm bound
//! stays off. Pure: the host proofs mount this file as it is.

/// Before the event's number, in hexadecimal.
pub(crate) const STORMED: &[u8] = b"A firmware event (GPE ";
pub(crate) const STORMED_END: &[u8] =
    b") fired without end and was turned off; what it reports goes unseen while it is off";

/// After the event's number: one whose method failed on its own, a level
/// event whose source is still asserting, left off for good.
pub(crate) const DISABLED_END: &[u8] =
    b") whose code failed was turned off; what it reports goes unseen while it is off";

/// After the event's number, before the seconds it is left off: one whose
/// method the budget kept cutting short, tried again after a back-off.
pub(crate) const CUT: &[u8] = b") kept running past its time and is left off for ";
pub(crate) const CUT_END: &[u8] = b" seconds, then tried again";

/// The event registers could not be read or written during an SCI.
pub(crate) const UNREACHABLE: &[u8] = b"The firmware's event registers cannot be reached: power \
    button, lid and battery events go unseen";

/// Before the device's path.
pub(crate) const WAKE: &[u8] = b"Wake: ";
/// After the path, before the event's number.
pub(crate) const WAKE_GPE: &[u8] = b" kept asking to wake without end (GPE ";
pub(crate) const WAKE_END: &[u8] =
    b"), so its wake event was turned off; it does not wake on its own until its driver arms it again";
