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

//! The look the capsule takes off a low battery, as the proofs call it.

use crate::link::find::Peer;
use crate::link::find_hid_with;
use crate::link::us::Us;
use crate::link::Env;
use nonos_bt_hci::host::DEFAULT_SCAN;
use nonos_bt_hci::{HciError, Host, Transport};

/// `find_hid_with` at the usual duty, as `run/links.rs` looks on a charged
/// battery or while pairing.
pub fn find_hid<T: Transport, E: Env>(
    host: &mut Host<T>,
    env: &mut E,
    us: &Us,
) -> Result<Option<Peer>, HciError> {
    find_hid_with(host, env, us, DEFAULT_SCAN)
}
