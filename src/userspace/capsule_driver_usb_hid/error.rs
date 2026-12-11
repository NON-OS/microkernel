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

//! `UsbHidError`: the USB HID driver capsule failure kinds, from a dead or
//! stale device to transport, protocol and short-reply errors.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsbHidError {
    Dead,
    Stale,
    InvalidArgument,
    DeviceFailure,
    NoHid,
    TransportFailure,
    ProtocolMismatch,
    ShortReply,
}
