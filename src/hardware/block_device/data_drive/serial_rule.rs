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

//! Which disk a data drive role is looked for on first: the one whose serial
//! names the role, as the QEMU command line sets it (tools/nonos_qemu
//! pkg_drive.py: NONOS-PACKAGES, NONOS-MODELS). The pass asks those disks
//! first, so the instance carrying the package drive serial is the one a
//! role is kept on, whichever instance number it has, and a second disk
//! with a packages header is refused as the duplicate. The serial only
//! orders the pass: a drive is still kept on its signed header alone, and a
//! disk with no serial, or one naming no role, is asked after, in its own
//! order. Pure, so kernel_proofs holds it.

use super::rule::{MODELS, PACKAGES};

pub(crate) const PACKAGES_SERIAL: &[u8] = b"NONOS-PACKAGES";
pub(crate) const MODELS_SERIAL: &[u8] = b"NONOS-MODELS";

/// The role a disk serial names: the bytes before the first zero, which
/// pads a serial shorter than the twenty bytes a device answers.
pub(crate) fn role_named(serial: &[u8]) -> Option<u8> {
    let end = serial.iter().position(|&b| b == 0).unwrap_or(serial.len());
    match &serial[..end] {
        s if s == PACKAGES_SERIAL => Some(PACKAGES),
        s if s == MODELS_SERIAL => Some(MODELS),
        _ => None,
    }
}

/// The order a pass asks `named.len()` disks in: those whose serial names a
/// role first, then the rest, each group in the order given.
pub(crate) fn asked_order(named: &[bool]) -> impl Iterator<Item = usize> + '_ {
    let first = (0..named.len()).filter(|&i| named[i]);
    first.chain((0..named.len()).filter(|&i| !named[i]))
}
