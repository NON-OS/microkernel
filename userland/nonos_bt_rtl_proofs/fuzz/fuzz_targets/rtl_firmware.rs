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

//! Any bytes as the epatch file, the config file and the ROM version the
//! RTL8821C Bluetooth loader is given; often framed with the signatures,
//! so the checks past them are reached. Nothing panics. A patch chosen
//! lies within the file; a config passed fills its length with whole
//! entries; the image is the patch with its last four octets the file's
//! firmware version, then the config; and its fragments cut it whole, in
//! order, each of 252 octets but the last, numbered as btrtl.c numbers.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_bt_rtl::config::{check, CONFIG_SIG};
use nonos_bt_rtl::epatch::{select, SIGNATURE};
use nonos_bt_rtl::fragments::{count, fragments, index, DATA_END, FRAGMENT};
use nonos_bt_rtl::image::image;
use nonos_bt_rtl::project::{project, EXTENSION_SIG, PROJECT_8821C};

fn within(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    i >= o && i + inner.len() <= o + outer.len()
}

/// The entries of `cfg` walked by their own lengths fill it exactly.
fn whole(cfg: &[u8]) -> bool {
    let mut at = 6;
    while at + 3 <= cfg.len() {
        at += 3 + usize::from(cfg[at + 2]);
    }
    at == cfg.len()
}

/// After the signature: version `v`, one patch for ROM `rom` of `len`
/// octets at the end of the 22-octet header, then `body`.
fn epatch(v: [u8; 4], rom: u8, len: u8, body: &[u8]) -> Vec<u8> {
    let mut t = v.to_vec();
    t.extend([1, 0]);
    t.extend((u16::from(rom) + 1).to_le_bytes());
    t.extend([len, 0, 22, 0, 0, 0]);
    t.extend_from_slice(body);
    t
}

fuzz_target!(|data: &[u8]| {
    let Some((&[how, rom, split], rest)) = data.split_first_chunk::<3>() else { return };
    let (f, c) = rest.split_at(usize::from(split).min(rest.len()));
    let mut fw = Vec::new();
    if how & 1 != 0 {
        fw.extend_from_slice(SIGNATURE);
    }
    match (how & 8, f.split_first_chunk::<5>()) {
        (8, Some((&[v0, v1, v2, v3, len], body))) => {
            fw.extend(epatch([v0, v1, v2, v3], rom, len, body))
        }
        _ => fw.extend_from_slice(f),
    }
    if how & 2 != 0 {
        fw.extend_from_slice(&[PROJECT_8821C, 1, 0]);
        fw.extend_from_slice(&EXTENSION_SIG);
    }
    let mut cfg = Vec::new();
    if how & 4 != 0 {
        cfg.extend_from_slice(&CONFIG_SIG.to_le_bytes());
        cfg.extend_from_slice(&(c.len() as u16).to_le_bytes());
    }
    cfg.extend_from_slice(c);

    if project(&fw).is_ok() {
        assert!(fw.ends_with(&EXTENSION_SIG));
    }
    if check(&cfg).is_ok() {
        assert_eq!(u32::from_le_bytes(cfg[..4].try_into().unwrap()), CONFIG_SIG);
        assert_eq!(usize::from(u16::from_le_bytes([cfg[4], cfg[5]])) + 6, cfg.len());
        assert!(whole(&cfg), "a config passed that its entries do not fill");
    }
    let chosen = select(&fw, rom);
    if let Ok(e) = chosen {
        assert!(fw.starts_with(SIGNATURE) && within(&fw, e.patch) && e.patch.len() >= 4);
        assert_eq!(project(&fw).ok(), Some(PROJECT_8821C));
    }
    let Ok(img) = image(&fw, &cfg, rom) else {
        assert!(chosen.is_err() || check(&cfg).is_err());
        return;
    };
    let patch = chosen.unwrap().patch;
    let cut = patch.len() - 4;
    assert_eq!(img.len(), patch.len() + cfg.len());
    assert_eq!((&img[..cut], &img[patch.len()..]), (&patch[..cut], &cfg[..]));
    assert_eq!(img[cut..patch.len()], fw[8..12], "the version replaces the tail");

    let n = count(img.len());
    let mut joined = Vec::with_capacity(img.len());
    for (i, (ix, part)) in fragments(&img).enumerate() {
        let last = i + 1 == n;
        assert_eq!(ix, index(i) | if last { DATA_END } else { 0 });
        assert!(i == 0 || index(i) != 0, "only the first fragment is 0");
        assert!(if last { part.len() < FRAGMENT } else { part.len() == FRAGMENT });
        joined.extend_from_slice(part);
    }
    assert_eq!(joined, img, "the fragments are the image, in order");
});
