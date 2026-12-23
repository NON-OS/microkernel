// NONOS Operating System (AGPL-3.0-or-later)
//! The random source of std for the port search: zeros, so a search starts
//! at the first port of the dynamic range and a proof knows each port.

pub fn fill_bytes(bytes: &mut [u8]) {
    bytes.fill(0);
}
