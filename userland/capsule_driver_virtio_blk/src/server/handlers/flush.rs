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

use super::status::status_of;
use crate::io::submit;
use crate::protocol::Request;
use crate::queue::Direction;
use crate::server::error::reply_with_status;
use crate::setup::Driver;

/// A device with no write cache took each write onto the medium when it
/// answered it: the flush is done without a request the device would refuse.
pub fn handle(driver: &mut Driver, req: &Request, tx: &mut [u8]) {
    if !driver.cache {
        reply_with_status(tx, req, status_of(Ok(())));
        return;
    }
    let outcome =
        submit(driver.transport, &mut driver.queue, driver.irq_grant, Direction::Flush, 0, 0);
    reply_with_status(tx, req, status_of(outcome));
}
