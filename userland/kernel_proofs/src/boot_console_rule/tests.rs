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

use super::console_rule::drives_console;

const INIT: &str = include_str!("../../../../src/arch/aarch64/boot/init.rs");
const DEVICES: &str =
    include_str!("../../../../src/arch/aarch64/boot/dtb_adapter/parse/devices.rs");

/// QEMU virt under the loader: the tree names /pl011@9000000 at 24 MHz,
/// the very UART of the default, and the kernel console has to come on.
#[test]
fn a_named_virt_pl011_under_a_loader_handoff_drives_the_console() {
    assert!(drives_console(true, true));
}

/// An Apple machine whose tree names no UART the kernel drives: a write to
/// the virt guess stops the core, so the console stays off.
#[test]
fn no_named_uart_under_a_loader_handoff_keeps_the_console_off() {
    assert!(!drives_console(false, true));
}

/// QEMU -kernel with no loader: the virt PL011 is the board, named or not.
#[test]
fn without_a_loader_the_console_is_driven_named_or_not() {
    assert!(drives_console(false, false));
    assert!(drives_console(true, false));
}

/// Comparing the UART against the default treated the named virt PL011 as
/// a guess and dropped every kernel line on QEMU virt under the loader.
#[test]
fn init_asks_the_rule_with_whether_the_tree_named_the_uart() {
    assert!(!INIT.contains("BootInfo::default().uart"), "the UART is compared to the default");
    let call = "drives_console(boot_info.uart_named, super::loader::taken().is_some())";
    let ask = INIT.find(call).unwrap_or(usize::MAX);
    let drive = INIT.find("uart::init_uart(&boot_info.uart)").unwrap_or(0);
    assert!(ask < drive, "init drives the UART only after asking the rule");
}

/// The flag is raised only where the tree hands over a UART, beside the
/// UART it describes.
#[test]
fn the_flag_is_set_only_where_the_tree_names_the_uart() {
    let named = DEVICES.find("if let Some(uart) = find_uart(fdt)").unwrap_or(usize::MAX);
    let tail = DEVICES.get(named..).unwrap_or("");
    let block = &tail[..tail.find("\n    }").unwrap_or(0)];
    assert!(block.contains("info.uart = uart;") && block.contains("info.uart_named = true;"));
    assert_eq!(DEVICES.matches("uart_named").count(), 1, "set in one place only");
}
