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

//! Any bytes as a PNVM file, through the driver's own `pnvm` mounted by
//! iwlwifi_proofs, often built TLV by TLV from the kinds it reads, with
//! SKU and hardware ids drawn from a few so that sections match, or as
//! one matching section of any number of chunks. Nothing
//! panics. A section found has one to MAX_CHUNKS chunks, each inside the
//! file, and is found the same twice; what the control region reserves
//! for the adapter covers that section's area.

#![no_main]

use iwlwifi_proofs::gen3::pnvm::{area_len, parse, reserve, MAX_CHUNKS};
use libfuzzer_sys::fuzz_target;

/// SEC_RT, HW_TYPE, PNVM_VERSION, PNVM_SKU, and one passed over.
const KINDS: [u32; 5] = [19, 58, 62, 64, 7];

/// TLVs from `b`, each a kind from `KINDS`, a short value padded to four
/// octets, and for SKU and HW_TYPE ids from a few.
fn file(mut b: &[u8]) -> Vec<u8> {
    let mut f = Vec::new();
    while let [k, n, rest @ ..] = b {
        let kind = KINDS[usize::from(*k % 5)];
        let mut v: Vec<u8> = match kind {
            64 => [u32::from(*n & 1), 0, 0].iter().flat_map(|w| w.to_le_bytes()).collect(),
            58 => [u16::from(*n & 1), 0x10].iter().flat_map(|w| w.to_le_bytes()).collect(),
            _ => {
                let len = usize::from(*n % 24).min(rest.len());
                rest[..len].to_vec()
            }
        };
        let used = if matches!(kind, 64 | 58) { 0 } else { v.len() };
        b = &rest[used..];
        f.extend(kind.to_le_bytes());
        f.extend((v.len() as u32).to_le_bytes());
        v.resize(v.len().next_multiple_of(4), 0);
        f.extend(v);
    }
    f
}

/// One section for SKU 0 on MAC 0, RF 0x10, with `n` chunks of four octets.
fn long(n: u8) -> Vec<u8> {
    let tlv =
        |k: u32, v: &[u8]| [&k.to_le_bytes()[..], &(v.len() as u32).to_le_bytes(), v].concat();
    let mut f = [tlv(64, &[0; 12]), tlv(58, &[0, 0, 0x10, 0])].concat();
    for i in 0..n {
        f.extend(tlv(19, &[i, 0, 0, 0, i, i, i, i]));
    }
    f
}

fn within(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    i >= o && i + inner.len() <= o + outer.len()
}

fuzz_target!(|data: &[u8]| {
    let Some((&[how, sku, mac], rest)) = data.split_first_chunk::<3>() else { return };
    let f = match how % 3 {
        0 => rest.to_vec(),
        1 => file(rest),
        _ => long(rest.first().copied().unwrap_or(0)),
    };
    let (sku, mac, rf) = ([u32::from(sku & 1), 0, 0], u16::from(mac & 1), 0x10);
    let reserved = reserve(&f, mac, rf);
    let Some(p) = parse(&f, sku, mac, rf) else { return };
    assert!((1..=MAX_CHUNKS).contains(&p.chunks.len()), "{} chunks", p.chunks.len());
    assert!(p.chunks.iter().all(|c| within(&f, c)), "a chunk outside the file");
    assert_eq!(parse(&f, sku, mac, rf), Some(p));
    let p = parse(&f, sku, mac, rf).unwrap();
    assert!(reserved >= area_len(&p), "the reserve short of a section it serves");
});
