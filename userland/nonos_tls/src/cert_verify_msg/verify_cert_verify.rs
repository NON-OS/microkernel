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

use crate::cert_verify_msg::{constants, verify_ecdsa, verify_rsa};

/// Check the server's CertificateVerify `body` against `leaf`, where `th` is
/// the transcript hash through the Certificate message.
pub fn verify_cert_verify(leaf: &[u8], th: &[u8], body: &[u8]) -> crate::crypto_port::Checked {
    if body.len() < 4 {
        return Ok(false);
    }
    let scheme = u16::from_be_bytes([body[0], body[1]]);
    let siglen = u16::from_be_bytes([body[2], body[3]]) as usize;
    if 4 + siglen != body.len() {
        return Ok(false);
    }
    // RFC 8446 4.4.3: 64 spaces, the context string, a zero, then the
    // transcript hash, which is the suite's hash long: 32 or 48 bytes.
    if th.len() != 32 && th.len() != crate::digest::MAX {
        return Ok(false);
    }
    let head = 64 + constants::LABEL.len() + 1;
    let mut whole = [0x20u8; 64 + 33 + 1 + crate::digest::MAX];
    whole[64..64 + constants::LABEL.len()].copy_from_slice(constants::LABEL);
    whole[head - 1] = 0x00;
    whole[head..head + th.len()].copy_from_slice(th);
    let blob = &whole[..head + th.len()];
    let Some(spki) = super::super::cert_spki::cert_spki(leaf) else {
        return Ok(false);
    };
    match scheme {
        0x0403 => verify_ecdsa::verify_ecdsa(spki, blob, &body[4..], 32),
        0x0503 => verify_ecdsa::verify_ecdsa(spki, blob, &body[4..], 48),
        0x0804 => verify_rsa::verify_rsa(1, 0, spki, &body[4..], blob),
        0x0805 => verify_rsa::verify_rsa(1, 1, spki, &body[4..], blob),
        0x0401 => verify_rsa::verify_rsa(0, 0, spki, &body[4..], blob),
        0x0807 => crate::verify_ed25519::verify_ed25519(spki, blob, &body[4..]),
        _ => Ok(false),
    }
}
