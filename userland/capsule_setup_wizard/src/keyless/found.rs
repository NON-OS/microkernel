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

/*
 * The keyboard drivers that run, by the services they serve: the PS/2
 * driver serves its name only once the controller answered its bring-up,
 * and the USB HID driver once the controllers are read. Each of the two I2C
 * drivers is asked what it holds: a keyboard it drives, or one it found and
 * cannot read, which it stays up to tell.
 */

use alloc::vec::Vec;

use nonos_libc::ipc_call;

/* What the I2C input driver holds of a keyboard. */
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum I2cKeyboard {
    #[default]
    None,
    Driven,
    /* Found, its keys of a kind this system cannot read. */
    Unread,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /* The built-in (PS/2) keyboard's controller answered. */
    pub built_in: bool,
    /* The USB input driver runs. */
    pub usb: bool,
    pub i2c: I2cKeyboard,
    /* DMA protection is off: no USB controller may be claimed. */
    pub dma_off: bool,
}

/* The I2C driver's wire: its magic, version and health op, and where the
 * keyboard bits sit in the reply (after the header and the status). */
const I2C_MAGIC: [u8; 4] = *b"DIHN";
const I2C_VERSION: u16 = 1;
const I2C_HEALTH: u16 = 1;
const I2C_HDR: usize = 20;
const I2C_KEYBOARD_AT: usize = I2C_HDR + 4 + 2;
const ASK_MS: u64 = 50;

pub fn look() -> Found {
    let up = |name: &[u8]| nonos_libc::slice::service::service_lookup_into(name, None, None) >= 0;
    Found {
        built_in: up(b"driver.ps2_kbd0"),
        usb: up(b"driver.usb_hid0"),
        i2c: ask_i2c(),
        dma_off: crate::setup::machine::dma_off_boot(),
    }
}

/* What both I2C drivers hold: each drives one device, so a keyboard may be
 * the second's, beside the first's touchpad. */
fn ask_i2c() -> I2cKeyboard {
    strongest(ask_i2c_one(b"driver.i2c_hid0"), ask_i2c_one(b"driver.i2c_hid1"))
}

/* The keyboard of the two answers that says most: one driven, else one
 * found and unread, else none. */
pub fn strongest(a: I2cKeyboard, b: I2cKeyboard) -> I2cKeyboard {
    let rank = |k: I2cKeyboard| match k {
        I2cKeyboard::None => 0,
        I2cKeyboard::Unread => 1,
        I2cKeyboard::Driven => 2,
    };
    if rank(b) > rank(a) {
        b
    } else {
        a
    }
}

/* One I2C driver's health answer, read for its keyboard bits. */
fn ask_i2c_one(service: &[u8]) -> I2cKeyboard {
    let mut port = 0u32;
    let named = nonos_libc::slice::service::service_lookup_into(service, Some(&mut port), None);
    if named < 0 || port == 0 {
        return I2cKeyboard::None;
    }
    let mut tx = [0u8; I2C_HDR];
    tx[0..4].copy_from_slice(&I2C_MAGIC);
    tx[4..6].copy_from_slice(&I2C_VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&I2C_HEALTH.to_le_bytes());
    tx[8..16].copy_from_slice(&7u64.to_le_bytes());
    let mut rx = [0u8; 96];
    let n = ipc_call(u64::from(port), &tx, &mut rx, ASK_MS);
    keyboard_of(&rx[..usize::try_from(n).unwrap_or(0).min(rx.len())])
}

/* The keyboard an I2C health reply names: its magic, an OK status, then
 * bit 0 of the keyboard byte for one driven, bit 1 for one unread. */
pub fn keyboard_of(reply: &[u8]) -> I2cKeyboard {
    let ok = reply.get(0..4) == Some(&I2C_MAGIC[..])
        && reply.get(I2C_HDR..I2C_HDR + 4) == Some(&[0, 0, 0, 0][..]);
    match reply.get(I2C_KEYBOARD_AT).filter(|_| ok) {
        Some(b) if b & 1 != 0 => I2cKeyboard::Driven,
        Some(b) if b & 2 != 0 => I2cKeyboard::Unread,
        _ => I2cKeyboard::None,
    }
}

impl Found {
    /* What was found, in plain words, a line each. */
    pub fn lines(&self) -> Vec<&'static [u8]> {
        let built_in: &[u8] = if self.built_in {
            b"Built-in keyboard: its controller answered, but no key came from it."
        } else {
            b"Built-in keyboard: none answered."
        };
        let usb: &[u8] = match (self.usb, self.dma_off) {
            (true, _) => b"USB keyboard: the ports are read; no USB keyboard sent a key.",
            (false, true) => b"USB keyboard: the USB ports are not read: DMA protection is off, so no USB controller may be claimed. Turn VT-d or AMD-Vi on in the firmware and restart.",
            (false, false) => b"USB keyboard: the USB ports are not read.",
        };
        let mut out = alloc::vec![built_in, usb];
        match self.i2c {
            I2cKeyboard::None => {}
            I2cKeyboard::Driven => {
                out.push(b"I2C keyboard: it is driven, but no key came from it.")
            }
            I2cKeyboard::Unread => out.push(
                b"I2C keyboard: one was found, but its keys are of a kind this system cannot read.",
            ),
        }
        out
    }
}
