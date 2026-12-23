// NONOS Operating System (AGPL-3.0-or-later)
//! What an I2C controller `_CRS` gives: no window from a Memory32Fixed of
//! base zero, no interrupt from an Extended Interrupt with an empty table,
//! both from descriptors that sit outside a resource Buffer, and the first
//! window and interrupt kept over later ones.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::aml::controller::parse_controller_crs;
use crate::arch::x86_64::acpi::aml::types::LpssController;
use crate::fixtures::{crs_buffer, ext_interrupt, memory32_fixed};

fn read(crs: &[u8]) -> LpssController {
    let mut ctl = LpssController::new(*b"INT33C2\0");
    parse_controller_crs(crs, &mut ctl);
    ctl
}

#[test]
fn a_window_of_base_zero_is_no_window() {
    let ctl = read(&crs_buffer(&memory32_fixed(0, 0x1000)));
    assert_eq!((ctl.mmio_base, ctl.mmio_size), (0, 0));
}

#[test]
fn an_interrupt_table_of_none_is_no_interrupt() {
    let empty: Vec<u8> = [&[0x89, 6, 0, 0x01, 0x00][..], &23u32.to_le_bytes()].concat();
    let crs = crs_buffer(&[memory32_fixed(0xFE10_3000, 0x1000), empty].concat());
    assert!(!read(&crs).has_irq);
}

#[test]
fn descriptors_outside_a_buffer_are_still_found() {
    let raw = [memory32_fixed(0xFE10_3000, 0x1000), ext_interrupt(23)].concat();
    let ctl = read(&raw);
    assert_eq!((ctl.mmio_base, ctl.has_irq, ctl.irq), (0xFE10_3000, true, 23));
}

#[test]
fn the_first_window_and_interrupt_are_kept() {
    let second = memory32_fixed(0xFE10_3000, 0x1000);
    let d = [memory32_fixed(0xFE10_2000, 0x1000), second, ext_interrupt(27)].concat();
    assert_eq!(read(&crs_buffer(&d)).mmio_base, 0xFE10_2000);
    let d = [ext_interrupt(27), ext_interrupt(28), memory32_fixed(0xFE10_2000, 0x1000)].concat();
    assert_eq!(read(&crs_buffer(&d)).irq, 27);
}
