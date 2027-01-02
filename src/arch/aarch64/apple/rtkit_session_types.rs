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

//! What one coprocessor session (rtkit_session.rs) is given, gives back
//! and refuses.

use super::rtkit::Message;
use super::rtkit_boot::Fault;

/// Messages held while the FIFO toward the coprocessor is full.
pub const HELD_MAX: usize = 16;

/// What a buffer at an address the coprocessor named is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// To be given there, or where there is room, and answered.
    Given,
    /// Memory of its own: it has it already and waits for no answer.
    Own,
    Refused,
}

/// Memory the coprocessor may reach: `bytes` for `endpoint`, mapped through
/// its IOMMU, at `at` when the coprocessor chose the address or anywhere
/// when it left that to the application processor. The device address, or
/// None when no memory or mapping could be had.
pub trait Buffers {
    fn give(&mut self, endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64>;

    /// What `bytes` at `at`, which the coprocessor named, are; asked first.
    fn named(&mut self, _endpoint: u8, _bytes: u64, _at: u64) -> Named {
        Named::Given
    }
}

/// What a poll came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The FIFO from the coprocessor was empty.
    Idle,
    /// Handled within the session: the handshake, a buffer, an echo.
    Handled,
    /// Syslog entry `index` is in the syslog buffer; it is acknowledged on
    /// the next poll, so the caller may read it in between.
    Syslog { index: u8 },
    /// A message for the driver of the coprocessor.
    App(Message),
    /// Two words that named no endpoint, read and set aside.
    Dropped,
}

/// Why a session stopped. A stopped session sends nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionError {
    Boot(Fault),
    /// More messages held than `HELD_MAX`: the coprocessor stopped reading.
    Stalled,
    /// No buffer for the request of the endpoint.
    NoBuffer(u8),
    /// A buffer asked for again, or one of a size or address RTKit
    /// message cannot carry.
    BadBuffer(u8),
    /// The crash log endpoint spoke after its buffer was given: the
    /// coprocessor crashed.
    Crashed,
    /// An application message before the handshake finished.
    Early(Message),
    /// An application endpoint the coprocessor did not announce, or one
    //those of / not an application.
    Unannounced(u8),
    Stopped,
}
