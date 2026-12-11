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

//! The CRB register map the driver writes, held to TCG PC Client Platform
//! TPM Profile (PTP) offsets and bits, and its waits to their order: a
//! renumbered register is a write the part takes as something else.

use super::regs::*;

#[test]
fn the_locality_and_identity_registers_are_the_ptps() {
    assert_eq!((TPM_LOC_CTRL, TPM_LOC_STS, TPM_INTERFACE_ID), (0x08, 0x0C, 0x30));
    assert_eq!((TPM_LOC_CTRL_REQUEST, TPM_LOC_CTRL_RELINQUISH, TPM_LOC_STS_GRANTED), (1, 2, 1));
    assert_eq!((TPM_INTF_TYPE_MASK, TPM_INTF_TYPE_CRB), (0x0F, 0x1));
    assert_eq!(TPM_INTF_TYPE_CRB & !TPM_INTF_TYPE_MASK, 0, "the type is inside its nibble");
}

#[test]
fn the_control_area_is_the_ptps() {
    let area = [
        TPM_CRB_CTRL_REQ,
        TPM_CRB_CTRL_STS,
        TPM_CRB_CTRL_START,
        TPM_CRB_CTRL_CMD_SIZE,
        TPM_CRB_CTRL_CMD_LADDR,
        TPM_CRB_CTRL_CMD_HADDR,
        TPM_CRB_CTRL_RSP_SIZE,
        TPM_CRB_CTRL_RSP_LADDR,
        TPM_CRB_CTRL_RSP_HADDR,
    ];
    assert_eq!(area, [0x00, 0x04, 0x0C, 0x18, 0x1C, 0x20, 0x24, 0x28, 0x2C]);
    for bit in [TPM_CRB_REQ_COMMAND_READY, TPM_CRB_STS_TPM_IDLE, TPM_CRB_START_GO] {
        assert_eq!(bit.count_ones(), 1, "{bit:#x} is one bit");
    }
    assert_eq!((TPM_CRB_REQ_COMMAND_READY, TPM_CRB_STS_TPM_IDLE, TPM_CRB_START_GO), (1, 2, 1));
}

#[test]
fn a_locality_is_granted_sooner_than_the_part_is_ready_and_ready_sooner_than_done() {
    const { assert!(LOCALITY_MS <= READY_MS && READY_MS < COMPLETE_MS) };
    assert_eq!(READY_MS, 2_000, "TCG PTP TIMEOUT_B");
}
