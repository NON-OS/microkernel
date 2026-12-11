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
//! How one position keys (or values) are stored: f16, or in blocks of 32
//! under an f16 scale at 8 or 4 bits. Decoding is the same arithmetic on
//! every machine, so a quantized cache gives every class the same bits.

use super::q4;
use crate::kernels::Kernels;
use crate::quant::{f16_to_f32, f32_to_f16};
use tide_abi::KvBits;

const BLOCK: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KvFormat {
    pub bits: KvBits,
    /// Values per row: every KV head of one position.
    pub width: usize,
    /// Values per row of keys, wider than the values' where a head key
    /// carries more than its value (the 192 against 128 of DeepSeek-V2).
    pub key_width: usize,
}

impl KvFormat {
    /// The quantized formats need whole blocks per head, so that a head
    /// values decode on their own.
    pub fn new(bits: KvBits, width: usize, head_dim: usize) -> Option<KvFormat> {
        KvFormat::split(bits, (width, head_dim), (width, head_dim))
    }

    /// A format whose keys and values differ in width: (row, head) each.
    pub fn split(bits: KvBits, keys: (usize, usize), values: (usize, usize)) -> Option<KvFormat> {
        let whole =
            |(row, head): (usize, usize)| row.is_multiple_of(BLOCK) && head.is_multiple_of(BLOCK);
        let format = KvFormat { bits, width: values.0, key_width: keys.0 };
        (bits == KvBits::F16 || (whole(keys) && whole(values))).then_some(format)
    }

    /// The format keys are kept in: 4-bit keys lose too much (a quarter of
    /// the next tokens change of a small model), so a 4-bit cache keeps its keys
    /// at 8 bits and only its values at 4.
    pub fn keys(&self) -> KvFormat {
        match self.bits {
            KvBits::Q4 => KvFormat { bits: KvBits::Q8, width: self.key_width, ..*self },
            _ => KvFormat { width: self.key_width, ..*self },
        }
    }

    /// Bytes of one row.
    pub fn row_bytes(&self) -> usize {
        match self.bits {
            KvBits::F16 => 2 * self.width,
            KvBits::Q8 => self.width / BLOCK * (2 + BLOCK),
            KvBits::Q4 => self.width / BLOCK * (2 + BLOCK / 2),
        }
    }

    pub fn encode(&self, x: &[f32], out: &mut [u8]) {
        match self.bits {
            KvBits::F16 => x
                .iter()
                .zip(out.chunks_exact_mut(2))
                .for_each(|(v, o)| o.copy_from_slice(&f32_to_f16(*v).to_le_bytes())),
            KvBits::Q8 => {
                for (xb, ob) in x.chunks_exact(BLOCK).zip(out.chunks_exact_mut(2 + BLOCK)) {
                    let d = xb.iter().fold(0f32, |m, v| m.max(libm::fabsf(*v))) / 127.0;
                    let inv = if d != 0.0 { 1.0 / d } else { 0.0 };
                    ob[..2].copy_from_slice(&f32_to_f16(d).to_le_bytes());
                    xb.iter()
                        .zip(&mut ob[2..])
                        .for_each(|(v, q)| *q = libm::roundf(v * inv) as i8 as u8);
                }
            }
            KvBits::Q4 => q4::encode(x, out),
        }
    }

    /// Values `first..first + out.len()` of a row; `first` and the length are
    /// whole blocks for the quantized formats.
    pub fn decode(&self, k: &Kernels, row: &[u8], first: usize, out: &mut [f32]) {
        match self.bits {
            KvBits::F16 => {
                // The widening of the class, exact on every class, a stretch at a time.
                let mut half = [0u16; 64];
                for (o, b) in out.chunks_mut(64).zip(row[2 * first..].chunks(128)) {
                    let h = &mut half[..o.len()];
                    h.iter_mut()
                        .zip(b.chunks_exact(2))
                        .for_each(|(h, b)| *h = u16::from_le_bytes([b[0], b[1]]));
                    k.widen(h, o);
                }
            }
            KvBits::Q8 => {
                let blocks = row[first / BLOCK * (2 + BLOCK)..].chunks_exact(2 + BLOCK);
                for (ob, b) in out.chunks_exact_mut(BLOCK).zip(blocks) {
                    let d = f16_to_f32(u16::from_le_bytes([b[0], b[1]]));
                    ob.iter_mut().zip(&b[2..]).for_each(|(o, q)| *o = d * (*q as i8 as f32));
                }
            }
            KvBits::Q4 => q4::decode(&row[first / BLOCK * (2 + BLOCK / 2)..], out),
        }
    }
}
