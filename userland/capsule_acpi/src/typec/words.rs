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

//! The USB-C lines in words a person reads: the controller and its ports,
//! what each port has attached and the power it gives or takes. Pure: the
//! host proofs mount this file as it is.

pub(crate) const PREFIX: &[u8] = b"USB-C (UCSI): ";
pub(crate) const RUNNING: &[u8] = b"running";
pub(crate) const STUCK: &[u8] = b"the USB-C controller stopped answering; resetting it";
pub(crate) const RETRY: &[u8] = b"resetting the USB-C controller failed; trying again later";
pub(crate) const FAILED: &[u8] = b"three resets failed; the USB-C ports are no longer read";
pub(crate) const STORM: &[u8] = b"the USB-C controller sent too many notices at once; they are \
    set aside and every port is read afresh";
pub(crate) const NO_CRS: &[u8] =
    b"the firmware gives no address for the USB-C controller (_CRS); not started";
pub(crate) const NO_WINDOW: &[u8] =
    b"the firmware gives no mailbox for the USB-C controller; not started";
pub(crate) const NO_DSM: &[u8] = b"the firmware's way to talk to the USB-C controller (_DSM) is \
    incomplete; not started";
pub(crate) const NO_ANSWER: &[u8] = b"the USB-C controller did not reset or answer; not started";

pub(crate) const PORT: &[u8] = b"USB-C port ";
pub(crate) const NOTHING: &[u8] = b": nothing attached";
pub(crate) const UNKNOWN: &[u8] = b": what is attached was not read";
pub(crate) const GIVING: &[u8] = b": attached, N\xC3\x98NOS giving it power";
pub(crate) const TAKING: &[u8] = b": attached, N\xC3\x98NOS taking power from it";
pub(crate) const CHARGER: &[u8] = b", a charger";
pub(crate) const OFFERED: &[u8] = b", offered up to ";
pub(crate) const USING: &[u8] = b" mW, using ";
pub(crate) const PORTS_FOUND: &[u8] = b" ports found (mailbox at ";
