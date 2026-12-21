// NONOS Operating System (AGPL-3.0-or-later)

//! Taking ownership of the NIC (`iwl_pcie_prepare_card_hw`): NIC_READY set
//! and read back, and when it does not stick, PREPARE asked for in bounded
//! rounds until it does.

use super::super::region::Clock;
use super::super::regs::*;
use super::reset::set;
use super::StartError;
use crate::regs::Mmio;

const READY_POLL_MS: u32 = 1;
const PREPARE_ROUNDS: u32 = 10;
const PREPARE_POLL_MS: u32 = 150;

// `iwl_pcie_set_hw_ready`.
fn set_hw_ready<M: Mmio, C: Clock>(m: &M, c: &mut C) -> bool {
    set(m, CSR_HW_IF_CONFIG_REG, HW_IF_CONFIG_NIC_READY);
    let ready = c.poll_for(READY_POLL_MS, &mut || {
        m.read32(CSR_HW_IF_CONFIG_REG) & HW_IF_CONFIG_NIC_READY != 0
    });
    if ready {
        set(m, CSR_MBOX_SET_REG, MBOX_SET_OS_ALIVE);
    }
    ready
}

/// `iwl_pcie_prepare_card_hw`: take ownership of the NIC.
pub fn prepare_card_hw<M: Mmio, C: Clock>(m: &M, c: &mut C) -> Result<(), StartError> {
    if set_hw_ready(m, c) {
        return Ok(());
    }
    set(m, CSR_DBG_LINK_PWR_MGMT_REG, RESET_LINK_PWR_MGMT_DISABLED);
    c.delay_us(1000);
    for _ in 0..PREPARE_ROUNDS {
        set(m, CSR_HW_IF_CONFIG_REG, HW_IF_CONFIG_PREPARE);
        let mut attempt = || set_hw_ready_once(m);
        if c.poll_for(PREPARE_POLL_MS, &mut attempt) {
            set(m, CSR_MBOX_SET_REG, MBOX_SET_OS_ALIVE);
            return Ok(());
        }
        c.delay_us(25_000);
    }
    Err(StartError::NotReady)
}

// One `set_hw_ready` probe without its own wait (the caller polls).
fn set_hw_ready_once<M: Mmio>(m: &M) -> bool {
    set(m, CSR_HW_IF_CONFIG_REG, HW_IF_CONFIG_NIC_READY);
    m.read32(CSR_HW_IF_CONFIG_REG) & HW_IF_CONFIG_NIC_READY != 0
}
