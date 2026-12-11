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
//! The CPU feature words of the kernel in a start header, read: `hwcap=<hex>`
//! and `hwcap2=<hex>` after the `nonos-start/1` magic word and before the
//! end word, and the Tide classes they show. Pure over the argv bytes, so
//! the host proofs hold it.

/// The first word of the header.
pub const MAGIC: &[u8] = b"\x01nonos-start/1";
/// The word that ends the header.
pub const END: &[u8] = b"\x01";

/// HWCAP_ASIMDDP: the SDOT and UDOT instructions.
pub const HWCAP_ASIMDDP: u64 = 1 << 20;
/// HWCAP2_SME: the streaming matrix extension.
pub const HWCAP2_SME: u64 = 1 << 23;
/// HWCAP2_SME_I8I32: SME int8 outer products into int32.
pub const HWCAP2_SME_I8I32: u64 = 1 << 26;

/// `(hwcap, hwcap2)` from an argv joined with NUL between words, as MkArgs
/// returns it: the header words only, `hwcap2` 0 when the header has no
/// such word. None without the header, its end word or a `hwcap` word, or
/// when a value is not lowercase hex.
pub fn caps(argv: &[u8]) -> Option<(u64, u64)> {
    let mut words = argv.split(|b| *b == 0);
    if words.next()? != MAGIC {
        return None;
    }
    let (mut hwcap, mut hwcap2) = (None, 0);
    for word in words {
        if word == END {
            return hwcap.map(|h| (h, hwcap2));
        }
        if let Some(v) = word.strip_prefix(b"hwcap=") {
            hwcap = Some(hex(v)?);
        } else if let Some(v) = word.strip_prefix(b"hwcap2=") {
            hwcap2 = hex(v)?;
        }
    }
    None
}

/// Lowercase hex with no prefix, at most 16 digits.
fn hex(v: &[u8]) -> Option<u64> {
    let digit = |b: &u8| b.is_ascii_digit() || (b'a'..=b'f').contains(b);
    if v.is_empty() || v.len() > 16 || !v.iter().all(digit) {
        return None;
    }
    u64::from_str_radix(core::str::from_utf8(v).ok()?, 16).ok()
}

/// Whether the words show ArmDot and ArmSme.
pub fn arm_classes((hwcap, hwcap2): (u64, u64)) -> (bool, bool) {
    let sme = HWCAP2_SME | HWCAP2_SME_I8I32;
    (hwcap & HWCAP_ASIMDDP != 0, hwcap2 & sme == sme)
}
