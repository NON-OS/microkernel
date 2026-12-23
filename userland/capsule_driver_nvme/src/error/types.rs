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

//! What can go wrong in the driver, each named for what the controller did.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NvmeError {
    ClaimFailed,
    BrokerCallFailed,
    UnsupportedController,
    UnsupportedPageSize,
    /// CAP.CSS does not list the NVM command set, the only one served.
    NoNvmCommandSet,
    ControllerTimeout,
    /// CSTS.CFS still set once CC.EN is clear and CAP.TO has passed: the
    /// reset that clears it did not.
    ControllerFatal,
    /// The monotonic clock could not be read, so no wait could be bounded.
    ClockFailed,
    AdminCommandFailed,
    InvalidTransfer,
    /// CSTS.SHST never read complete within the shutdown budget (RTD3E,
    /// capped): the power-off goes on without it.
    ShutdownTimeout,
    /// The broker granted fewer bytes than asked, or memory not page
    /// aligned: queues, PRPs and the host memory buffer all assume both.
    DmaGrantShort,
    /// CAP.MQES allows fewer entries than the I/O queue pair has
    /// (nvm::constants::IO_ENTRIES): the controller would be given a queue
    /// larger than it supports.
    QueueTooShallow,
}

pub type NvmeResult<T> = Result<T, NvmeError>;
