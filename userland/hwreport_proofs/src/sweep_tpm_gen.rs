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

//! What a TPM could leak into a boot log, made at random: an endorsement or
//! attestation key certificate as DER bytes, PEM text or hex, quote bytes,
//! and the digest of an endorsement public key. Each comes back as the log
//! lines that carry it and the values none of which may reach a report.

use crate::rng::Rng;

fn bytes(rng: &mut Rng, least: usize, more: usize) -> Vec<u8> {
    let n = least + rng.below(more.max(1));
    (0..n).map(|_| rng.next() as u8).collect()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in b.chunks(3) {
        let v = c.iter().enumerate().fold(0u32, |v, (i, x)| v | u32::from(*x) << (16 - 8 * i));
        for i in 0..4 {
            let pad = i > c.len();
            out.push(if pad { '=' } else { char::from(A[(v >> (18 - 6 * i) & 63) as usize]) });
        }
    }
    out
}

fn der(rng: &mut Rng) -> Vec<u8> {
    let body = bytes(rng, 64, 160);
    let mut d = vec![0x30, 0x82, (body.len() >> 8) as u8, body.len() as u8];
    d.extend(body);
    d
}

/// One piece of TPM material: the lines it is written in, and what of it
/// must not be found in a report (`text`) or as any 16 bytes (`binary`).
pub struct Planted {
    pub lines: Vec<Vec<u8>>,
    pub text: Vec<String>,
    pub binary: Vec<Vec<u8>>,
}

pub fn tpm_material(rng: &mut Rng, glue: &str) -> Planted {
    let mut p = Planted { lines: Vec::new(), text: Vec::new(), binary: Vec::new() };
    match rng.below(6) {
        0 => {
            let d = der(rng);
            p.lines.push([glue.as_bytes(), &d].concat());
            p.binary.push(d);
        }
        1 => {
            let b64 = base64(&der(rng));
            let body: Vec<String> = b64
                .as_bytes()
                .chunks(64)
                .map(|c| String::from_utf8_lossy(c).into_owned())
                .collect();
            p.lines.push(b"-----BEGIN CERTIFICATE-----".to_vec());
            p.lines.extend(body.iter().map(|l| l.as_bytes().to_vec()));
            p.lines.push(b"-----END CERTIFICATE-----".to_vec());
            p.text.extend(body.into_iter().filter(|l| l.len() >= 20));
        }
        2 => {
            let h = hex(&der(rng));
            p.lines.push(format!("{glue}{h}").into_bytes());
            p.text.push(h);
        }
        3 => {
            let mut q = vec![0xff, b'T', b'C', b'G', 0x80, 0x18];
            q.extend(bytes(rng, 60, 80));
            p.lines.push([glue.as_bytes(), &q].concat());
            p.binary.push(q);
        }
        4 => {
            let h = hex(&bytes(rng, 32, 0));
            p.lines.push(format!("{glue}sha256:{h} x").into_bytes());
            p.text.push(h);
        }
        _ => {
            let b = base64(&bytes(rng, 32, 0));
            p.lines.push(format!("{glue}{b}").into_bytes());
            p.text.push(b);
        }
    }
    p
}
