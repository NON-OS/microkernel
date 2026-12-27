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

//! OP_REFUSE_HID: the client will not drive the device at an address in
//! reach (transaction/types/refuse.rs).

use crate::driver::Driver;
use crate::protocol::{Request, E_INVAL, E_OK};
use crate::server::respond;

/// Take the one address in `body` out of reach for the session, and fall
/// back to the devices declared on the controller that are left; the client
/// lets go of it. An address not in the client's reach changes nothing and
/// is refused.
pub fn handle(driver: &Driver, sender_pid: u32, req: &Request, body: &[u8], out: &mut [u8]) {
    let reach = driver.reach_for(sender_pid);
    let Some((&addr, reg)) =
        body.first().filter(|_| body.len() == 1).and_then(|a| Some((a, reach.desc_reg(*a)?)))
    else {
        let _ = respond::send(sender_pid, req, E_INVAL, &[], out);
        return;
    };
    let refused = driver.refused.get().with(addr, reg);
    driver.refused.set(refused);
    driver.reach.set(driver.fallback.without(&refused));
    let mut seats = driver.seats.get();
    seats.let_go(sender_pid);
    driver.seats.set(seats);
    let _ = respond::send(sender_pid, req, E_OK, &[], out);
}
