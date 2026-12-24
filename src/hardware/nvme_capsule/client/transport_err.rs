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

//! The transport's errors as this driver's own. A request the driver never
//! answered within the transport's wait, or never took in, is said once on
//! serial in plain words; the caller is given it back as a transport failure,
//! which a store caller is told as a timeout.

use super::super::error::DriverNvmeError;
use crate::services::lifecycle::transport::TransportError;

pub(super) fn map_err(e: TransportError) -> DriverNvmeError {
    match e {
        TransportError::Dead => DriverNvmeError::Dead,
        TransportError::Stale => DriverNvmeError::Stale,
        TransportError::TransportFailure => no_answer(),
        TransportError::ProtocolMismatch => DriverNvmeError::ProtocolMismatch,
    }
}

fn no_answer() -> DriverNvmeError {
    use core::sync::atomic::{AtomicBool, Ordering};
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::Relaxed) {
        crate::sys::serial::println(
            b"[NVME] the driver gave no answer in time; the request was given up",
        );
    }
    DriverNvmeError::TransportFailure
}
