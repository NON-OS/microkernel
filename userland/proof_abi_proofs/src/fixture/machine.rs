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

//! A machine bundle of the fixture device for one nonce, and the pins a
//! verifier of it holds.

use std::sync::OnceLock;

use nonos_proof_abi::{encode_machine, machine_ctx, machine_scope};

use super::device::{make, Proven};
use super::honest::Pinned;

pub const MACHINE_NONCE: [u8; 32] = [0x6E; 32];

fn proven() -> &'static Proven {
    static ONE: OnceLock<Proven> = OnceLock::new();
    ONE.get_or_init(|| make(machine_ctx(&MACHINE_NONCE), machine_scope(&MACHINE_NONCE)))
}

/// The device entry of the fixture device for MACHINE_NONCE, and its pins.
pub fn machine_device() -> (&'static [u8], Pinned) {
    let p = proven();
    let pinned = Pinned {
        boot_root: p.boot_root,
        kernel_root: p.kernel_root,
        registrars: vec![p.registry],
        supervisors: Vec::new(),
        vendor: Vec::new(),
    };
    (&p.section, pinned)
}

/// The bundle a MACHINE job of the fixture device answers, and its pins.
pub fn machine() -> (Vec<u8>, Pinned) {
    let (device, pinned) = machine_device();
    (encode_machine(&MACHINE_NONCE, device).expect("a bundle"), pinned)
}
