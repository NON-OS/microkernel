// NONOS Operating System (AGPL-3.0-or-later)
//! The numbers of registers and bits as their sources have them. The models
//! name them by the constants of the driver, and would follow a wrong one.

use crate::apple::asc_cpu::{CPU_CONTROL, CPU_RUN, CPU_RUN_LATE, CPU_STATUS, CPU_WINDOW_LEN};
use crate::apple::asc_cpu::{OUTBOX_CONTROL, OUTBOX_ON};
use crate::dart::regs;

/// AsahiLinux/linux at 8488d50bbc52, drivers/soc/apple/rtkit-helper.c, for
/// the control register and its run bit; the rest as asc_cpu.rs says.
#[test]
fn the_registers_of_an_asc_cpu() {
    assert_eq!((CPU_CONTROL.offset(), CPU_STATUS.offset()), (0x44, 0x48));
    assert_eq!((OUTBOX_CONTROL.offset(), CPU_WINDOW_LEN), (0x8114, 0x8118));
    assert_eq!((CPU_RUN, CPU_RUN_LATE, OUTBOX_ON), (0x10, 0x20, 1));
}

/// The names regs.rs takes from Linux, drivers/iommu/apple-dart.c.
#[test]
fn the_bits_of_a_dart() {
    assert_eq!((regs::TCR_TRANSLATE_ENABLE, regs::TCR_BYPASS_DART), (1, 2));
    assert_eq!((regs::TCR_FOUR_LEVEL, regs::TTBR_VALID), (8, 1));
    assert_eq!((regs::PROTECT_TTBR_TCR, regs::ERROR_FLAG), (1, 0x8000_0000));
    assert_eq!((regs::TLB_CMD_BUSY, regs::TLB_CMD_FLUSH_SID), (0x8000_0000, 0x100));
}
