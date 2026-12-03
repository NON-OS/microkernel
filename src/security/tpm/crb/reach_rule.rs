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

//! What physical memory a CRB part answers on, pure, so kernel_proofs holds
//! it (tpm2/reach_tests.rs): the control area the TPM2 table names, and the
//! command and response buffers the part publishes in its control registers.
//!
//! On Intel's firmware TPM all three sit in the register window, which the
//! MMIO broker and the ACPI region rule already keep from capsules. On AMD's,
//! and any part whose control area the table puts elsewhere, they are in
//! firmware's own reserved memory, which the ACPI rule grants: a capsule
//! holding those pages drives the TPM itself, past every rule the kernel
//! keeps over machine keys (the PCRs are in their booted state, so the key's
//! policy is met), and derives any capsule's key.

extern crate alloc;

use alloc::vec::Vec;

use super::regs::{
    MAX_PLAUSIBLE_BUFFER, TPM_CRB_CTRL_CMD_HADDR, TPM_CRB_CTRL_CMD_LADDR, TPM_CRB_CTRL_CMD_SIZE,
    TPM_CRB_CTRL_RSP_HADDR, TPM_CRB_CTRL_RSP_LADDR, TPM_CRB_CTRL_RSP_SIZE,
};

const PAGE: u64 = 0x1000;
/// The control registers this driver reads end here (regs.rs).
const CONTROL_SPAN: u64 = 0x30;

/// The page spans, `[start, end)`, of the control area at `control` and of
/// the buffers `reg` reads out of it. A buffer whose size or address the
/// driver would not believe (buffer.rs) is left out: the driver never uses
/// it either.
pub(crate) fn reach(control: u64, reg: impl Fn(u32) -> Option<u32>) -> Vec<(u64, u64)> {
    let mut out = Vec::with_capacity(3);
    if let Some(span) = pages(control, CONTROL_SPAN) {
        out.push(span);
    }
    let cmd = buffer(reg(TPM_CRB_CTRL_CMD_SIZE), reg(TPM_CRB_CTRL_CMD_LADDR), reg(TPM_CRB_CTRL_CMD_HADDR));
    if let Some(span) = cmd {
        out.push(span);
    }
    let rsp = buffer(reg(TPM_CRB_CTRL_RSP_SIZE), reg(TPM_CRB_CTRL_RSP_LADDR), reg(TPM_CRB_CTRL_RSP_HADDR));
    if let Some(span) = rsp {
        out.push(span);
    }
    out
}

/// The pages of one buffer the part publishes: its size and the two halves
/// of its address as read. None when a register was not read, or the driver
/// would not believe the buffer (buffer.rs), or its span wraps.
pub(crate) fn buffer(size: Option<u32>, low: Option<u32>, high: Option<u32>) -> Option<(u64, u64)> {
    let (size, low, high) = (size?, low?, high?);
    let at = (u64::from(high) << 32) | u64::from(low);
    if size == 0 || size > MAX_PLAUSIBLE_BUFFER || at == 0 {
        return None;
    }
    pages(at, u64::from(size))
}

/// The whole pages under `[at, at + len)`, or none when it wraps.
pub(crate) fn pages(at: u64, len: u64) -> Option<(u64, u64)> {
    let end = at.checked_add(len)?.checked_add(PAGE - 1)? & !(PAGE - 1);
    Some((at & !(PAGE - 1), end))
}
