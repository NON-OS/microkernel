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

//! `OP_SERIAL`: the disk serial, from a GET_ID request, answered as
//! the sectors of a read are. The kernel tells the package drive from the data
//! disk by it. A device that does not know the request answers UNSUPP,
//! which reaches the caller as E_IO, as any refused request does.

use super::read::reply_read;
use super::status::status_of;
use crate::constants::ID_BYTES;
use crate::io::submit;
use crate::protocol::Request;
use crate::queue::Direction;
use crate::server::error::reply_with_status;
use crate::setup::Driver;

pub fn handle(driver: &mut Driver, req: &Request, tx: &mut [u8]) {
    let outcome =
        submit(driver.transport, &mut driver.queue, driver.irq_grant, Direction::Id, 0, 0);
    match outcome {
        Ok(()) => reply_read(driver, req, tx, ID_BYTES as usize),
        Err(_) => {
            reply_with_status(tx, req, status_of(outcome));
        }
    }
}
