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

//! Every `Device (...)` in an AML block with the name of the object that
//! encloses it. Firmware commonly declares a touchpad as
//! `Scope (\_SB.PCI0.I2C1) { Device (TPD0) { ... } }` and leaves the
//! I2cSerialBus ResourceSource to be filled at run time, so the enclosing
//! scope is the only static record of which controller the pad hangs off.
//!
//! A bounded byte scan, like the rest of the extractor: a Scope or Device
//! opcode only counts when its package length fits inside the enclosing
//! object and its name is a well-formed AML NameString, which keeps a stray
//! 0x10 inside a buffer from opening a phantom scope.

use alloc::vec::Vec;

use super::package::{first_nested_device, package, DEVICE_OP, EXT_OP_PREFIX};

const SCOPE_OP: u8 = 0x10;
const MAX_STEPS: usize = 4_000_000;
const MAX_DEPTH: usize = 32;

pub(super) struct DeviceNode {
    /// The NameSeg of the Device.
    pub name: [u8; 4],
    /// The NameSeg of the Scope or Device that encloses it, zero at the root.
    pub parent: [u8; 4],
    /// The objects of the Device, `aml[body_start..body_end]`: its package up
    /// to the first nested Device. Offsets, not a slice, as the extraction
    /// takes no borrowed slice inside a struct.
    pub body_start: usize,
    pub body_end: usize,
}

impl DeviceNode {
    pub(super) fn body<'a>(&self, aml: &'a [u8]) -> &'a [u8] {
        &aml[self.body_start..self.body_end]
    }
}

pub(super) fn devices(aml: &[u8]) -> Vec<DeviceNode> {
    let mut out = Vec::new();
    // Open scopes: (end offset, NameSeg).
    let mut stack: Vec<(usize, [u8; 4])> = Vec::new();
    let mut i = 0usize;
    let mut steps = 0usize;
    while i + 1 < aml.len() && steps < MAX_STEPS {
        steps += 1;
        while !stack.is_empty() && i >= stack[stack.len() - 1].0 {
            stack.pop();
        }
        let op_len = if aml[i] == EXT_OP_PREFIX && aml[i + 1] == DEVICE_OP {
            2
        } else if aml[i] == SCOPE_OP {
            1
        } else {
            i += 1;
            continue;
        };
        let is_device = op_len == 2;
        let pkg_at = i + op_len;
        let enclosing_end = if stack.is_empty() { aml.len() } else { stack[stack.len() - 1].0 };
        let Some((pkg_end, name_end)) = package(aml, pkg_at, enclosing_end) else {
            i += 1;
            continue;
        };
        let mut name = [0u8; 4];
        name.copy_from_slice(&aml[name_end - 4..name_end]);
        if is_device {
            let body_end = first_nested_device(aml, name_end, pkg_end);
            let parent = if stack.is_empty() { [0; 4] } else { stack[stack.len() - 1].1 };
            out.push(DeviceNode { name, parent, body_start: name_end, body_end });
        }
        if stack.len() < MAX_DEPTH {
            stack.push((pkg_end, name));
        }
        i = name_end;
    }
    out
}
