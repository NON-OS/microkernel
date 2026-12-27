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

use super::header_rule::{overlay, shape, Refused, HEADER_BYTES};
use super::rule::{Drives, Offer, MODELS};

fn header(role: u32, version: u32, serial: u64) -> Box<[u8; HEADER_BYTES]> {
    let mut b = Box::new([0u8; HEADER_BYTES]);
    b[..8].copy_from_slice(b"NONOSPKD");
    b[8..12].copy_from_slice(&version.to_le_bytes());
    b[12..16].copy_from_slice(&role.to_le_bytes());
    b[184..200].copy_from_slice(b"nonos.pkg-drive\0");
    b[200..208].copy_from_slice(&serial.to_le_bytes());
    for (i, x) in b[256..].iter_mut().enumerate() {
        *x = i as u8;
    }
    b
}

#[test]
fn a_drive_header_is_its_magic_role_version_domain_and_a_serial_past_the_floor() {
    assert_eq!(shape(&header(2, 1, 9), 0), Ok((2, 9)));
    assert_eq!(shape(&header(2, 1, 9), 9), Ok((2, 9)), "at the floor");
    assert_eq!(shape(&header(2, 1, 8), 9), Err(Refused::Rollback));
    assert_eq!(shape(&header(2, 2, 9), 0), Err(Refused::Version));
    assert_eq!(shape(&header(3, 1, 9), 0), Err(Refused::NotADrive));
    let mut b = header(1, 1, 9);
    b[184] = b'N';
    assert_eq!(shape(&b, 0), Err(Refused::Domain));
    b[..8].copy_from_slice(b"NONOSTR1");
    assert_eq!(shape(&b, 0), Err(Refused::NotADrive));
}

/// The sectors of the header come from the verified copy, whatever the disk
/// gave; sectors past it are those of the disk.
#[test]
fn reads_of_the_header_are_answered_from_the_verified_copy() {
    let kept = header(2, 1, 9);
    let mut out = vec![0xEEu8; 8192];
    overlay(0, &mut out, &kept);
    assert_eq!(&out[..HEADER_BYTES], &kept[..]);
    assert!(out[HEADER_BYTES..].iter().all(|&x| x == 0xEE));
    let mut out = vec![0xEEu8; 1024];
    overlay(7, &mut out, &kept);
    assert_eq!(&out[..512], &kept[3584..]);
    assert!(out[512..].iter().all(|&x| x == 0xEE));
    let mut out = vec![0xEEu8; 512];
    overlay(8, &mut out, &kept);
    assert!(out.iter().all(|&x| x == 0xEE), "past the header");
    overlay(u64::MAX, &mut out, &kept);
    assert!(out.iter().all(|&x| x == 0xEE), "no wrap");
}

#[test]
fn a_dropped_role_takes_the_next_verified_drive() {
    let mut d: Drives<u8> = Drives::new();
    assert_eq!(d.offer(MODELS, 3, 100, None), Offer::Kept);
    assert_eq!(d.offer(MODELS, 4, 200, None), Offer::Duplicate);
    d.forget(MODELS);
    assert_eq!(d.get(MODELS), None);
    assert_eq!(d.offer(MODELS, 4, 200, None), Offer::Kept);
}

const PASS: &str = include_str!("../../../../src/hardware/block_device/data_drive/pass.rs");
const MOD: &str = include_str!("../../../../src/hardware/block_device/data_drive/mod.rs");
const VERIFY: &str = include_str!("../../../../src/hardware/block_device/data_drive/verify.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

/// A drive is kept only when its header shape and both signatures pass;
/// a refused one counts for no role; reads overlay the kept header and drop
/// a drive whose disk failed or changed.
#[test]
fn only_a_verified_header_keeps_a_drive_and_a_changed_disk_is_dropped() {
    let p = flat(PASS);
    assert!(p.contains("Ok((role,serial))ifverify::signed_by_anchor(&block)=>{letSome(floor)=super::floor::floor(role)else{continue;};ifserial<floor{refused(b,Refused::Rollback);continue;}role}"));
    let offer = p.find(".offer(role,b,sectors,nonos)").expect("offer");
    assert!(p.find("signed_by_anchor").unwrap() < offer, "verified before it is offered");
    let v = flat(VERIFY);
    assert!(v.contains("sigs.iter().all(|&(alg,sig)|"), "both signatures");
    let m = flat(MOD);
    assert!(m.contains(
        "if!still_there(role,disk,&header){drop_role(role);returnErr(DriveError::NoDrive);}"
    ));
    assert!(m.contains("ifletErr(e)=read_on(disk,lba,out){drop_role(role);returnErr(DriveError::Disk(e));}overlay(lba,out,&header);"));
}
