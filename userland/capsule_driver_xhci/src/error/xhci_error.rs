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

//! What can go wrong in the driver, each named for what the controller or
//! broker did.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XhciError {
    BrokerCallFailed(i64),
    ControllerUnsupported,
    ResetTimeout,
    ControllerNotReadyTimeout,
    StartTimeout,
    HaltTimeout,
    CommandRingFull,
    TransferRingFull,
    NoDeviceOnPort,
    PortResetTimeout,
    TransferCompletionTimeout,
    CommandCompletionTimeout,
    CommandCompletionFailed(u8),
    UnexpectedCompletionSlot,
    TransferCompletionFailed(u8),
    /// Every place for an armed TRB's event (interrupt, polled bulk IN, isoch)
    /// is taken.
    TooManyArmed,
    /// USBSTS reads all ones (the controller is gone) or reports a Host
    /// System Error or Host Controller Error, or an abort never stopped
    /// the command ring.
    ControllerDead,
}
