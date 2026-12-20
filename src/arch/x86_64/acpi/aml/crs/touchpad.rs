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

//! A touchpad `_CRS`: the I2C slave address and the GpioInt pin, each with
//! the controller its own descriptor names. Walked by declared length
//! first, byte-scanned for what the walk leaves unset.

use super::buffer::resource_bytes;
use super::descriptors::{
    parse_gpio_controller, parse_gpio_int, parse_i2c_controller, parse_i2c_serial_bus,
};
use super::walk::{scan_large_descriptors, walk_large_descriptors};
use crate::arch::x86_64::acpi::aml::types::I2cHidDevice;

/// Large-descriptor lead bytes, bit 7 set over the type: SerialBus is type
/// 0x0E, GPIO Connection type 0x0C.
const LEAD_SERIAL_BUS: u8 = 0x8E;
const LEAD_GPIO: u8 = 0x8C;

/// Parse a `_CRS` value (as located by the scanner) into the resource fields of
/// `dev`. Fills `slave_addr` from the first I2C descriptor and `gpio_pin` from
/// the first GpioInt descriptor. Missing descriptors leave the corresponding
/// field at its default. Never panics.
pub fn parse_crs(crs_value: &[u8], dev: &mut I2cHidDevice) {
    // Preferred path: unwrap the Buffer and walk the descriptor list by its
    // declared lengths. `resource_bytes` copes with both a bare Buffer and a
    // method body that returns one (it locates the first BufferOp).
    if let Some(bytes) = resource_bytes(crs_value) {
        walk_descriptors(bytes, dev);
    }

    // Fallback: when the walk leaves a field unset (a Buffer wrapper at an
    // unexpected offset, an unusual BufferSize encoding, or a _CRS method
    // body that could not be unwrapped), scan the raw region for the lead
    // bytes. A large descriptor carries its own length, so once the lead
    // byte and its type field check, the payload offsets hold.
    if dev.slave_addr == 0 || !dev.has_gpio {
        scan_descriptors(crs_value, dev);
    }
}

/// Apply one large descriptor to the touchpad's fields: the I2C slave address
/// from a SerialBus descriptor and the GPIO pin from a GpioInt descriptor.
fn fill_touchpad_descriptor(lead: u8, data: &[u8], dev: &mut I2cHidDevice) {
    match lead {
        // The first descriptor of each kind wins; a later one falls to the
        // last arm and changes nothing.
        LEAD_SERIAL_BUS if dev.slave_addr == 0 => {
            if let Some(addr) = parse_i2c_serial_bus(data) {
                dev.slave_addr = addr;
                // The controller name must come from the same fragment
                // that supplied the address: a body scan can walk several
                // ResourceTemplate fragments (multi-SKU firmware keeps
                // alternatives side by side), and pairing the address from
                // one with the ResourceSource of another names the wrong
                // bus.
                if let Some(ctrl) = parse_i2c_controller(data) {
                    dev.controller = ctrl;
                }
            }
        }
        LEAD_GPIO if !dev.has_gpio => {
            if let Some(pin) = parse_gpio_int(data) {
                dev.gpio_pin = pin;
                dev.has_gpio = true;
                // Same-fragment rule as the I2C controller name above: the
                // community name must come from the descriptor that
                // supplied the pin, or a multi-SKU body scan can pair the
                // pin with another template's community.
                if let Some(ctrl) = parse_gpio_controller(data) {
                    dev.gpio_controller = ctrl;
                }
            }
        }
        _ => {}
    }
}

/// Fill the touchpad's I2C address and GPIO pin from a length-delimited
/// descriptor list.
fn walk_descriptors(bytes: &[u8], dev: &mut I2cHidDevice) {
    walk_large_descriptors(bytes, |lead, data| {
        fill_touchpad_descriptor(lead, data, dev);
        false
    });
}

/// Fill still-unset touchpad fields from a raw `_CRS` region by byte-scanning
/// for the I2cSerialBus (0x8E) and GpioInt (0x8C) descriptors directly.
fn scan_descriptors(region: &[u8], dev: &mut I2cHidDevice) {
    scan_large_descriptors(region, |lead, data| {
        fill_touchpad_descriptor(lead, data, dev);
        dev.slave_addr != 0 && dev.has_gpio
    });
}
