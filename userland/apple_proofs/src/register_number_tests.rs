// NONOS Operating System (AGPL-3.0-or-later)
//! The numbers of registers and bits as their sources have them. The models
//! name them by the constants of the driver, and would follow a wrong one.

use crate::apple::asc_cpu::{CPU_CONTROL, CPU_RUN, CPU_RUN_LATE, CPU_STATUS, CPU_WINDOW_LEN};
use crate::apple::asc_cpu::{OUTBOX_CONTROL, OUTBOX_ON};
use crate::apple::{
    ans_regs, asc_mailbox, dchid_frame, dchid_pad, dchid_start, dockchannel, rtkit,
};
use crate::apple::{fiq_sources, hid_record, smc_types, wdt};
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
    assert_eq!((regs::TLB_CMD.offset(), regs::PROTECT.offset()), (0x80, 0x200));
    assert_eq!((regs::TCR_TRANSLATE_ENABLE, regs::TCR_BYPASS_DART), (1, 2));
    assert_eq!((regs::TCR_FOUR_LEVEL, regs::TTBR_VALID), (8, 1));
    assert_eq!((regs::PROTECT_TTBR_TCR, regs::ERROR_FLAG), (1, 0x8000_0000));
    assert_eq!((regs::TLB_CMD_BUSY, regs::TLB_CMD_FLUSH_SID), (0x8000_0000, 0x100));
}

/// Linux, drivers/soc/apple/mailbox.c, the ASC variant.
#[test]
fn the_registers_of_a_mailbox() {
    use asc_mailbox::*;
    assert_eq!((A2I_CONTROL.offset(), I2A_CONTROL.offset()), (0x110, 0x114));
    assert_eq!((A2I_SEND0.offset(), A2I_SEND1.offset()), (0x800, 0x808));
    assert_eq!((I2A_RECV0.offset(), I2A_RECV1.offset()), (0x830, 0x838));
    assert_eq!((CONTROL_FULL, CONTROL_EMPTY, WINDOW_LEN), (0x1_0000, 0x2_0000, 0x840));
}

/// AsahiLinux/m1n1 at 5d915bad, src/rtkit.c.
#[test]
fn the_endpoints_and_power_states_of_rtkit() {
    use rtkit::{ep, power};
    assert_eq!((ep::MGMT, ep::CRASHLOG, ep::SYSLOG, ep::DEBUG), (0, 1, 2, 3));
    assert_eq!((ep::IOREPORT, ep::OSLOG, ep::APP_FIRST), (4, 8, 0x20));
    assert_eq!((power::OFF, power::SLEEP, power::QUIESCED), (0, 1, 0x10));
    assert_eq!((power::ON, power::IDLE, power::INIT), (0x20, 0x201, 0x220));
}

/// NVMe 2.0, 3.1.3.5 and 3.1.3.6: CC and CSTS.
#[test]
fn the_bits_of_an_nvme_controller() {
    use ans_regs::*;
    assert_eq!((CC.offset(), CSTS.offset()), (0x14, 0x1c));
    assert_eq!((CC_EN, CC_SHN_NORMAL, CC_ENABLE), (1, 0x4000, 0x46_0001));
    assert_eq!((CSTS_RDY, CSTS_CFS, CSTS_SHST, CSTS_SHST_DONE), (1, 2, 0xc, 8));
}

/// AsahiLinux/linux at 201be96, drivers/soc/apple/dockchannel.c.
#[test]
fn the_registers_of_a_dockchannel() {
    use dockchannel::*;
    let config = [CONFIG_TX_THRESH, CONFIG_RX_THRESH].map(|r| (r.data, r.offset));
    assert_eq!(config, [(false, 0), (false, 4)]);
    let data = [DATA_TX8, DATA_TX32, DATA_TX_FREE, DATA_RX8, DATA_RX32, DATA_RX_COUNT];
    assert!(data.iter().all(|r| r.data));
    assert_eq!(data.map(|r| r.offset), [0x4, 0x10, 0x14, 0x1c, 0x28, 0x2c]);
    assert_eq!((CONFIG_LEN, DATA_LEN), (8, 0x30));
}

/// AsahiLinux/linux at 201be96, drivers/hid/dockchannel-hid/dockchannel-hid.c.
#[test]
fn the_words_of_the_hid_transport() {
    assert_eq!((dchid_frame::CHANNEL_CMD, dchid_frame::CHANNEL_REPORT), (0x11, 0x12));
    assert_eq!((dchid_start::COMM_FLAGS, dchid_start::FEATURE_GET), (0x80, 0x81));
    assert_eq!((dchid_start::CMD_ENABLE_INTERFACE, dchid_start::CMD_ACK_GPIO_CMD), (0xb4, 0xa1));
    assert_eq!((dchid_pad::CMD_RESET_INTERFACE, dchid_pad::CMD_SEND_FIRMWARE), (0x40, 0x95));
    assert_eq!((dchid_pad::SURFACE_REPORT, dchid_start::GPIO_REFUSED), (0xd9, 0xe000_f00d));
}

/// AsahiLinux/linux at 201be96, drivers/watchdog/apple_wdt.c.
#[test]
fn the_registers_of_the_watchdog() {
    use wdt::*;
    assert_eq!((WD1_CUR_TIME, WD1_BITE_TIME, WD1_CTRL), (0x10, 0x14, 0x1c));
    assert_eq!((CTRL_RESET_EN, WINDOW_LEN, CLOCK_HZ), (4, 0x20, 24_000_000));
    assert_eq!(RESET_WAIT_MS, 150, "as long as Linux waits for the reset");
}

/// AsahiLinux/linux at 201be96, drivers/mfd/macsmc.c, the source of smc.rs.
#[test]
fn the_words_of_the_smc() {
    use smc_types::*;
    assert_eq!((ENDPOINT, SHMEM_SIZE), (0x20, 0x1000));
    assert_eq!((MSG_READ_KEY, MSG_WRITE_KEY, MSG_GET_KEY_INFO), (0x10, 0x11, 0x13));
    assert_eq!((MSG_INITIALIZE, MSG_NOTIFICATION, MSG_RW_KEY), (0x17, 0x18, 0x20));
}

/// Linux, drivers/irqchip/irq-apple-aic.c.
#[test]
fn the_bits_a_fiq_is_told_by() {
    assert_eq!((fiq_sources::IPI_SR_PENDING, fiq_sources::UPMSR_IACT), (1, 1));
}

/// The first byte of each record the HID capsule reads, as hid_record.rs
/// writes the format down.
#[test]
fn the_kinds_of_a_hid_record() {
    let bytes = |kind| [kind, 3, 1, 0, 9, 0, 0, 0, 0xaa];
    for (kind, name) in [
        (1, hid_record::KIND_DESCRIPTOR),
        (2, hid_record::KIND_REPORT),
        (4, hid_record::KIND_FEATURE),
    ] {
        assert_eq!(hid_record::record(&bytes(kind)), Some((name, 3, 9, &[0xaa][..])));
    }
    assert!([0, 3, 5].iter().all(|&kind| hid_record::record(&bytes(kind)).is_none()));
}
