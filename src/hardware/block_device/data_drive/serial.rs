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

//! The backends a pass asks, those whose serial names a role first
//! (serial_rule.rs). Only a virtio-blk instance is asked its serial: the
//! runner gives the package and model drives as virtio-blk functions, and
//! the other rows keep the order they had.

use alloc::vec::Vec;

use super::super::backend::Backend;
use super::super::kind::Kind;
use super::super::order::order;
use super::serial_rule::{asked_order, role_named};

/// Every backend, in the order a pass asks them.
pub(super) fn by_serial() -> Vec<Backend> {
    let all: Vec<Backend> = order().collect();
    let named: Vec<bool> = all.iter().map(|b| names_a_role(*b)).collect();
    asked_order(&named).map(|i| all[i]).collect()
}

fn names_a_role(b: Backend) -> bool {
    if b.kind() != Kind::VirtioBlk {
        return false;
    }
    let serial = crate::hardware::virtio_blk_capsule::serial(b.key as usize);
    serial.is_ok_and(|s| role_named(&s).is_some())
}
