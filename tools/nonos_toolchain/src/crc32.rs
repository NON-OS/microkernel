// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The CRC-32 a GPT header and its entry array carry (UEFI 2.10, 5.3.2:
//! the IEEE 802.3 polynomial, reflected, with the final complement).

const POLY: u32 = 0xEDB8_8320;

pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, &b| {
        (0..8).fold(crc ^ u32::from(b), |c, _| if c & 1 == 1 { (c >> 1) ^ POLY } else { c >> 1 })
    })
}
