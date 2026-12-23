// NONOS Operating System (AGPL-3.0-or-later)
//! AML builders for the HID-over-I2C proofs: package lengths, names,
//! strings, EISA ids, Buffers, Devices and Scopes, the I2cSerialBus,
//! GpioInt and Extended IRQ descriptors a touchpad's `_CRS` carries, and the
//! HID-over-I2C `_DSM` that names its descriptor register.

use alloc::vec::Vec;

pub const PNP0C50: [u8; 4] = [0x41, 0xD0, 0x0C, 0x50];

pub fn pkg(content: &[u8]) -> Vec<u8> {
    let n = content.len();
    let mut out = if n + 1 < 64 {
        alloc::vec![(n + 1) as u8]
    } else {
        let t = n + 2;
        assert!(t < 4096);
        alloc::vec![0x40 | (t & 0xF) as u8, (t >> 4) as u8]
    };
    out.extend_from_slice(content);
    out
}

pub fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

pub fn name(seg: &[u8; 4], value: &[u8]) -> Vec<u8> {
    cat(&[&[0x08], seg, value])
}

pub fn string(s: &str) -> Vec<u8> {
    cat(&[&[0x0D], s.as_bytes(), &[0]])
}

pub fn eisa(id: [u8; 4]) -> Vec<u8> {
    cat(&[&[0x0C], &id])
}

pub fn buffer(bytes: &[u8]) -> Vec<u8> {
    let inner = cat(&[&[0x0A, bytes.len() as u8], bytes]);
    cat(&[&[0x11], &pkg(&inner)])
}

pub fn device(seg: &[u8; 4], body: &[u8]) -> Vec<u8> {
    cat(&[&[0x5B, 0x82], &pkg(&cat(&[seg, body]))])
}

pub fn scope(path: &[u8], body: &[u8]) -> Vec<u8> {
    cat(&[&[0x10], &pkg(&cat(&[path, body]))])
}

pub fn large(lead: u8, data: &[u8]) -> Vec<u8> {
    cat(&[&[lead], &(data.len() as u16).to_le_bytes(), data])
}

pub fn i2c_bus(addr: u16, speed: u32, source: &str) -> Vec<u8> {
    let mut d = alloc::vec![0x02, 0x00, 0x01, 0x02, 0x00, 0x00, 0x01, 0x06, 0x00];
    d.extend_from_slice(&speed.to_le_bytes());
    d.extend_from_slice(&addr.to_le_bytes());
    d.extend_from_slice(source.as_bytes());
    d.push(0);
    large(0x8E, &d)
}

pub fn gpio_int(pin: u16, int_flags: u16, source: &str) -> Vec<u8> {
    let name_offset = 25u16;
    let vendor_offset = name_offset + source.len() as u16 + 1;
    let mut d = alloc::vec![0x01, 0x00, 0x01, 0x00];
    d.extend_from_slice(&int_flags.to_le_bytes());
    d.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00]);
    d.extend_from_slice(&23u16.to_le_bytes());
    d.push(0);
    d.extend_from_slice(&name_offset.to_le_bytes());
    d.extend_from_slice(&vendor_offset.to_le_bytes());
    d.extend_from_slice(&0u16.to_le_bytes());
    d.extend_from_slice(&pin.to_le_bytes());
    d.extend_from_slice(source.as_bytes());
    d.push(0);
    large(0x8C, &d)
}

pub fn ext_irq(gsi: u32, flags: u8) -> Vec<u8> {
    let mut d = alloc::vec![flags, 0x01];
    d.extend_from_slice(&gsi.to_le_bytes());
    large(0x89, &d)
}

pub fn template(descs: &[Vec<u8>]) -> Vec<u8> {
    let mut b = descs.concat();
    b.extend_from_slice(&[0x79, 0x00]);
    buffer(&b)
}

pub const GUID: [u8; 16] = [
    0xF7, 0xF6, 0xDF, 0x3C, 0x67, 0x42, 0x55, 0x45, 0xAD, 0x05, 0xB3, 0x0A, 0x3D, 0x89, 0x38, 0xDE,
];

pub fn method(seg: &[u8; 4], flags: u8, body: &[u8]) -> Vec<u8> {
    cat(&[&[0x14], &pkg(&cat(&[seg, &[flags], body]))])
}

pub fn if_(pred: &[u8], body: &[u8]) -> Vec<u8> {
    cat(&[&[0xA0], &pkg(&cat(&[pred, body]))])
}

/// `_DSM` with the HID-over-I2C GUID returning `function_one` for Arg2 == 1.
pub fn dsm(function_one: &[u8]) -> Vec<u8> {
    let guid = buffer(&GUID);
    let zero = if_(&[0x93, 0x6A, 0x00], &[0xA4, 0x11, 0x03, 0x01, 0x03]);
    let one = if_(&[0x93, 0x6A, 0x01], &cat(&[&[0xA4], function_one]));
    let branch = if_(&cat(&[&[0x93, 0x68], &guid]), &cat(&[&zero, &one]));
    method(b"_DSM", 0x0C, &branch)
}
