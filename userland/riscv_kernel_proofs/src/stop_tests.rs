// NONOS Operating System (AGPL-3.0-or-later)
//! Where the riscv64 boot defers or stops: PMP left to the firmware, a console
//! that waits a bounded time, a named stop for a device that does not start,
//! and the VM layer taking the boot root as the satp of riscv64 gives it. Read
//! from the source of the kernel.

use crate::source::{code, order};

#[test]
fn pmp_is_left_to_the_firmware() {
    let init = code("arch/riscv64/security/init.rs");
    assert!(!init.contains("pmp"), "an S-mode kernel touches no PMP CSR");
    assert!(!std::path::Path::new("../../src/arch/riscv64/security/pmp.rs").exists());
}

#[test]
fn the_console_waits_a_bounded_time() {
    let c = code("arch/common/console_uart.rs");
    let rv = &c[c.find("mod rv_uart").expect("the riscv64 console")..];
    assert!(rv.contains("if (0..TX_TRIES).any(|_| port.is_tx_ready()) {\nport.putc(ch);\n}"));
}

#[test]
fn the_vm_layer_adopts_the_boot_root_undecoded() {
    // read_root returns the physical base of the table; a riscv64 entry keeps its
    // address at bit 10, so decoding the root as an entry put it 4x too high.
    let init = code("memory/paging/manager/core/init.rs");
    order(
        &init,
        &["let root = read_root();", "self.active_page_table = Some(PhysAddr::new(root));"],
    );
    assert!(!init.contains("descriptor::address"), "the root is not an entry");
    assert!(!std::path::Path::new("../../src/arch/paging/ported.rs").exists());
}

#[test]
fn a_device_that_does_not_start_stops_the_boot_by_name() {
    let init = code("arch/riscv64/boot/init.rs");
    assert!(!init.contains("cpu::halt()"), "no silent halt in the boot steps");
    order(
        &init,
        &[
            "unsafe { plic::init_plic(boot_info.plic_base) }.is_err()",
            "the PLIC did not start; stopping",
            "timer::init_timer().is_err()",
            "the timer did not start; stopping",
            "fn stop(why: &[u8]) -> ! {",
            "serial::println(why);",
            "halt_loop()",
        ],
    );
}
