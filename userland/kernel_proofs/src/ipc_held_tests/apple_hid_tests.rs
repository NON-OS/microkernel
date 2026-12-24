// NONOS Operating System (AGPL-3.0-or-later)
//! The keyboard of an Apple silicon Mac: spawned only where the machine
//! describes it, asking for IPC, memory and input posting and no hardware at
//! all, reached by no capsule, and in no x86_64 kernel.

use super::common::owner;
use super::held::{callers_of, endpoint_admits};

const SPAWN: &str = include_str!("../../../../src/hardware/apple_hid_capsule/spawn.rs");

#[test]
fn the_apple_keyboard_driver_holds_no_hardware() {
    for line in [
        "const SERVICE_NAME: &str = \"driver.apple_hid0\";",
        "const SERVICE_PORT: u32 = 4556;",
        "const REPLY_PORT: u32 = 4557;",
        "const REPLY_INBOX: &str = \"endpoint.4294967491\";",
    ] {
        assert!(SPAWN.contains(line), "{line}");
    }
    for asked in ["IPC", "Memory", "InputSource"] {
        assert!(SPAWN.contains(&format!("Capability::{asked}")), "it needs {asked}");
    }
    for absent in ["DeviceEnum", "Driver", "Mmio", "Irq", "Dma", "Pio"] {
        assert!(!SPAWN.contains(&format!("Capability::{absent}")), "it asks for {absent}");
    }
}

#[test]
fn it_starts_only_where_the_machine_describes_its_keyboard() {
    let plan = include_str!("../../../../src/userspace/init/spawn_plan/drivers_input.rs");
    let at = |s: &str| plan.find(s).expect(s);
    assert!(at("if !crate::arch::apple_hid_described()") < at("c::spawn_driver_apple_hid_capsule"));
}

#[test]
fn no_x86_64_kernel_compiles_it() {
    let facade = include_str!("../../../../src/arch/apple_hid.rs");
    let guard = "#[cfg(all(feature = \"nonos-capsule-driver-apple-hid\", not(target_arch = \"aarch64\")))]\ncompile_error!";
    assert!(facade.contains(guard));
}

#[test]
fn nothing_reaches_the_apple_keyboard_driver() {
    assert_eq!(callers_of("driver.apple_hid0"), Some(&[][..]));
    let others = owner(&["driver.usb_hid0", "app.terminal", "compositor", "input_router"]);
    assert!(!endpoint_admits("driver.apple_hid0", None, others), "a capsule reaches it");
}
