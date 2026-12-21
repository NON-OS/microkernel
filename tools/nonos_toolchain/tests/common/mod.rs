// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A stick image as `sgdisk -o -n 1:2048:0 -t 1:EF00` leaves it, and the
//! checks a firmware makes of a GPT, written apart from the packer so a
//! fault in its table code is not mirrored here.

use std::path::PathBuf;

pub const ESP_TYPE: [u8; 16] = [
    0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11, 0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B,
];

pub fn crc(bytes: &[u8]) -> u32 {
    let mut c = u32::MAX;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 == 1 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn long(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().expect("8 bytes"))
}

fn header(lba: u64, alt: u64, array: u64, last_usable: u64, array_crc: u32) -> Vec<u8> {
    let mut h = vec![0u8; 512];
    h[..8].copy_from_slice(b"EFI PART");
    h[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
    h[12..16].copy_from_slice(&92u32.to_le_bytes());
    for (at, v) in [(24, lba), (32, alt), (40, 34), (48, last_usable), (72, array)] {
        h[at..at + 8].copy_from_slice(&v.to_le_bytes());
    }
    h[56..72].copy_from_slice(&[0x4e; 16]);
    h[80..84].copy_from_slice(&128u32.to_le_bytes());
    h[84..88].copy_from_slice(&128u32.to_le_bytes());
    h[88..92].copy_from_slice(&array_crc.to_le_bytes());
    let sum = crc(&h[..92]);
    h[16..20].copy_from_slice(&sum.to_le_bytes());
    h
}

/// An image of `sectors` with one ESP from sector 2048 to the last usable,
/// its bytes a pattern, so a write into it shows.
pub fn base_image(name: &str, sectors: u64) -> (PathBuf, Vec<u8>) {
    let n = usize::try_from(sectors).expect("sectors") * 512;
    let mut img: Vec<u8> = (0..n).map(|i| u8::try_from(i % 251).expect("byte")).collect();
    let last = sectors - 1;
    let mut array = vec![0u8; 128 * 128];
    array[..16].copy_from_slice(&ESP_TYPE);
    array[16..32].copy_from_slice(&[0x11; 16]);
    array[32..40].copy_from_slice(&2048u64.to_le_bytes());
    array[40..48].copy_from_slice(&(last - 33).to_le_bytes());
    let mut mbr = vec![0u8; 512];
    mbr[446..462].copy_from_slice(&[0, 0, 2, 0, 0xEE, 0xFF, 0xFF, 0xFF, 1, 0, 0, 0, 0, 0, 0, 0]);
    mbr[458..462].copy_from_slice(&u32::try_from(last).expect("u32").to_le_bytes());
    mbr[510..].copy_from_slice(&[0x55, 0xAA]);
    let ac = crc(&array);
    let backup_array = usize::try_from(last - 32).expect("lba") * 512;
    for (at, bytes) in [
        (0, mbr),
        (512, header(1, last, 2, last - 33, ac)),
        (1024, array.clone()),
        (backup_array, array),
        (n - 512, header(last, 1, last - 32, last - 33, ac)),
    ] {
        img[at..at + bytes.len()].copy_from_slice(&bytes);
    }
    let path =
        std::env::temp_dir().join(format!("nonos_toolchain-{name}-{}.img", std::process::id()));
    std::fs::write(&path, &img).expect("write image");
    (path, img)
}

/// Each used entry of a GPT a firmware takes whole, as (type, first, last,
/// name); panics naming the first rule the table breaks.
pub fn entries(img: &[u8]) -> Vec<([u8; 16], u64, u64, String)> {
    assert_eq!(img.len() % 512, 0, "whole sectors");
    let last = img.len() as u64 / 512 - 1;
    assert_eq!((img[450], &img[510..512]), (0xEE, &[0x55u8, 0xAA][..]), "protective mbr");
    let mbr = u32::from_le_bytes(img[458..462].try_into().expect("4"));
    assert_eq!(u64::from(mbr), last.min(u64::from(u32::MAX)), "mbr covers the disk");
    let sector = |lba: u64| &img[usize::try_from(lba * 512).expect("lba")..][..512];
    let (p, b) = (sector(1), sector(last));
    for (h, me, alt) in [(p, 1, last), (b, last, 1)] {
        let mut z = h[..92].to_vec();
        z[16..20].fill(0);
        assert_eq!(&h[16..20], &crc(&z).to_le_bytes(), "header crc at {me}");
        assert_eq!((&h[..8], long(h, 24), long(h, 32)), (&b"EFI PART"[..], me, alt));
        assert_eq!(long(h, 48), last - 33, "last usable at {me}");
    }
    assert_eq!((long(p, 72), long(b, 72)), (2, last - 32), "array lbas");
    let array = |lba: u64| &img[usize::try_from(lba * 512).expect("lba")..][..128 * 128];
    assert_eq!(array(2), array(last - 32), "both arrays equal");
    assert_eq!(&p[88..92], &crc(array(2)).to_le_bytes(), "array crc");
    let mut used: Vec<_> = array(2)
        .chunks_exact(128)
        .filter(|e| e[..16] != [0; 16])
        .map(|e| {
            let name: Vec<u16> =
                e[56..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            let name = String::from_utf16_lossy(&name).trim_end_matches('\0').to_owned();
            (e[..16].try_into().expect("16"), long(e, 32), long(e, 40), name)
        })
        .collect();
    used.sort_by_key(|u| u.1);
    for w in used.windows(2) {
        assert!(w[0].2 < w[1].1, "entries overlap");
    }
    assert!(used.iter().all(|u| u.1 >= 34 && u.1 <= u.2 && u.2 <= last - 33), "inside usable");
    used
}
