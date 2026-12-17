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

//! Typed fields of beacon API JSON: decimal quantities as strings, hex of
//! an exact length, and branches of an exact depth. Anything else is Json.

use alloc::vec::Vec;

use crate::error::LightError;
use crate::json::{field, items, string};

pub fn value<'a>(obj: &'a [u8], key: &[u8]) -> Result<&'a [u8], LightError> {
    field(obj, key).ok_or(LightError::Json)
}

pub fn text<'a>(obj: &'a [u8], key: &[u8]) -> Result<&'a [u8], LightError> {
    string(value(obj, key)?).ok_or(LightError::Json)
}

/// A decimal uint64 in a string, digits only.
pub fn dec_u64(obj: &[u8], key: &[u8]) -> Result<u64, LightError> {
    let digits = text(obj, key)?;
    if digits.is_empty() || digits.len() > 20 {
        return Err(LightError::Json);
    }
    digits.iter().try_fold(0u64, |n, &d| {
        let digit = u64::from(d.checked_sub(b'0').filter(|v| *v < 10).ok_or(LightError::Json)?);
        n.checked_mul(10).and_then(|n| n.checked_add(digit)).ok_or(LightError::Json)
    })
}

/// A decimal uint256 in a string, as 32 bytes little-endian.
pub fn dec_u256(obj: &[u8], key: &[u8]) -> Result<[u8; 32], LightError> {
    let digits = text(obj, key)?;
    if digits.is_empty() || digits.len() > 78 {
        return Err(LightError::Json);
    }
    let mut limbs = [0u64; 4];
    for &d in digits {
        let mut carry =
            u128::from(d.checked_sub(b'0').filter(|v| *v < 10).ok_or(LightError::Json)?);
        for limb in limbs.iter_mut() {
            let wide = u128::from(*limb).checked_mul(10).and_then(|w| w.checked_add(carry));
            let wide = wide.ok_or(LightError::Json)?;
            *limb = u64::try_from(wide & u128::from(u64::MAX)).map_err(|_| LightError::Json)?;
            carry = wide >> 64;
        }
        if carry != 0 {
            return Err(LightError::Json);
        }
    }
    let mut out = [0; 32];
    for (chunk, limb) in out.chunks_exact_mut(8).zip(limbs) {
        chunk.copy_from_slice(&limb.to_le_bytes());
    }
    Ok(out)
}

/// "0x" and exactly 2N hex digits.
pub fn hex_text<const N: usize>(text: &[u8]) -> Result<[u8; N], LightError> {
    let bytes = hex_bytes(text, N)?;
    bytes.try_into().map_err(|_| LightError::Json)
}

pub fn hex<const N: usize>(obj: &[u8], key: &[u8]) -> Result<[u8; N], LightError> {
    hex_text(text(obj, key)?)
}

/// "0x" and an even count of hex digits, at most `most` bytes.
pub fn hex_bytes(text: &[u8], most: usize) -> Result<Vec<u8>, LightError> {
    let digits = text.strip_prefix(b"0x").ok_or(LightError::Json)?;
    if !digits.len().is_multiple_of(2) || digits.len() / 2 > most {
        return Err(LightError::Json);
    }
    let nibble = |c: u8| char::from(c).to_digit(16).and_then(|v| u8::try_from(v).ok());
    digits
        .chunks_exact(2)
        .map(|p| match p {
            [hi, lo] => Some(nibble(*hi)? << 4 | nibble(*lo)?),
            _ => None,
        })
        .collect::<Option<Vec<u8>>>()
        .ok_or(LightError::Json)
}

/// A branch of exactly N nodes.
pub fn branch<const N: usize>(obj: &[u8], key: &[u8]) -> Result<[[u8; 32]; N], LightError> {
    let nodes = items(value(obj, key)?, N).ok_or(LightError::Json)?;
    let nodes: Vec<[u8; 32]> = nodes
        .iter()
        .map(|n| hex_text(string(n).ok_or(LightError::Json)?))
        .collect::<Result<_, _>>()?;
    nodes.try_into().map_err(|_| LightError::Json)
}
