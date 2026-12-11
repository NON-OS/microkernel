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
//! Transfers on the endpoints of a device: control, interrupt-IN and bulk.
pub(super) mod bulk;
mod get_device_descriptor;
pub(crate) mod issue_control_transfer;
mod poll_interrupt_in;
pub(crate) mod transfer_event;
pub(crate) mod wait_transfer_completion;
pub use bulk::{
    bulk_transfer, poll_bulk_in, reset_bulk_endpoint, stream_transfer, write_bulk_input,
    write_stream_input, BulkEndpoint, BulkPipes, BulkPoll, StreamPipe, MAX_LOG2,
};
pub use get_device_descriptor::{
    get_device_descriptor, read_device_descriptor, DEVICE_DESCRIPTOR_LEN, DEVICE_DESCRIPTOR_PREFIX,
};
pub use issue_control_transfer::{issue_control_transfer, ControlRequest, CONTROL_TD_TRBS};
pub use poll_interrupt_in::{poll_interrupt_in, IntrPoll};
