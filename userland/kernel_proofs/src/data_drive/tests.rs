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

use super::rule::{bound, role_of, Drives, Offer, Shape, MAX_READ, MODELS, PACKAGES};

fn sector(magic: &[u8; 8], role: u32) -> [u8; 512] {
    let mut s = [0u8; 512];
    s[..8].copy_from_slice(magic);
    s[12..16].copy_from_slice(&role.to_le_bytes());
    s
}

#[test]
fn only_the_magic_and_a_known_role_make_a_drive() {
    assert_eq!(role_of(&sector(b"NONOSPKD", 1)), Some(PACKAGES));
    assert_eq!(role_of(&sector(b"NONOSPKD", 2)), Some(MODELS));
    for role in [0, 3, 0x0100_0001, u32::MAX] {
        assert_eq!(role_of(&sector(b"NONOSPKD", role)), None, "role {role:#x}");
    }
    assert_eq!(role_of(&sector(b"NONOSTR1", 1)), None, "a store is no drive");
    assert_eq!(role_of(&sector(b"NONOSPKD", 1)[..15]), None, "too short to say");
}

#[test]
fn one_drive_a_role_and_never_the_nonos_disk() {
    let mut d: Drives<u8> = Drives::new();
    assert_eq!(d.offer(PACKAGES, 7, 100, Some(7)), Offer::NonosDisk);
    assert_eq!(d.get(PACKAGES), None);
    assert_eq!(d.offer(PACKAGES, 3, 100, Some(7)), Offer::Kept);
    assert_eq!(d.offer(PACKAGES, 3, 100, Some(7)), Offer::Again);
    assert_eq!(d.offer(PACKAGES, 4, 999, Some(7)), Offer::Duplicate);
    assert_eq!(d.get(PACKAGES), Some((3, 100)), "the first stays");
    assert_eq!(d.offer(MODELS, 4, 999, None), Offer::Kept);
    assert_eq!(d.get(MODELS), Some((4, 999)));
    assert_eq!(d.offer(0, 5, 1, None), Offer::Duplicate, "no slot for role 0");
    assert_eq!(d.offer(3, 5, 1, None), Offer::Duplicate, "nor for role 3");
    assert_eq!(d.get(0), None);
}

#[test]
fn a_read_is_whole_sectors_bounded_and_inside_the_drive() {
    assert_eq!(bound(0, 512, 1), Ok(()));
    assert_eq!(bound(99, 512, 100), Ok(()));
    assert_eq!(bound(100, 512, 100), Err(Shape::Range));
    assert_eq!(bound(0, MAX_READ, MAX_READ / 512), Ok(()));
    assert_eq!(bound(0, MAX_READ + 512, u64::MAX), Err(Shape::Length));
    assert_eq!(bound(0, 0, 10), Err(Shape::Length));
    assert_eq!(bound(0, 511, 10), Err(Shape::Length));
    assert_eq!(bound(u64::MAX, 512, u64::MAX), Err(Shape::Range), "no wrap");
}

const WALK: &str = include_str!("../../../../src/hardware/block_device/boot_loop.rs");
const DRIVE: &str = include_str!("../../../../src/hardware/block_device/data_drive/mod.rs");

/// The pass of the NONOS disk skips a data drive, so no store or plan write is
/// ever aimed at one; the drive module itself has no write path.
#[test]
fn a_data_drive_is_never_written() {
    let s: String = WALK.split_whitespace().collect();
    assert!(s.contains("letrows=g.rows().filter(|&b|!super::data_drive::is_data_drive(b));"));
    assert!(
        !DRIVE.contains("write(") && !DRIVE.contains("write::") && !DRIVE.contains("write_"),
        "no write in the drive module"
    );
}

const HANDLER: &str = include_str!("../../../../src/syscall/microkernel/drive_read.rs");
const RIGHTS: &str = include_str!("../../../../src/syscall/caps/checks/drive.rs");
const TABLE: &str = include_str!("../../../../src/syscall/contract/cap_table/mk_device.rs");
const AMBIENT: &str = include_str!("../../../../src/process/core/table/ambient.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

/// The right of each role reads the drive of that role alone, asked before anything
/// is read; the gate of the call takes either right; and neither is ever ambient.
#[test]
fn each_role_is_read_under_its_own_right() {
    let r = flat(RIGHTS);
    assert!(
        r.contains("1=>Some(Capability::DrivePackages),2=>Some(Capability::DriveModels),_=>None,")
    );
    assert!(r.contains("drive_right(role).is_some_and(|c|self.grants(c))&&self.is_valid()"));
    let h = flat(HANDLER);
    let gate = h.find("if!crate::syscall::caps::current_caps_or_default().can_drive_role(role){returnERRNO_PERM;}").expect("gate");
    assert!(gate < h.find("read_drive(role,lba,&mutbuf)").expect("read"), "asked first");
    assert!(flat(TABLE).contains("SyscallNumber::MkDriveRead=>caps.can_drive_read(),"));
    let a = flat(AMBIENT);
    assert!(
        a.contains("|Capability::DrivePackages.bit()|Capability::DriveModels.bit()|"),
        "never ambient"
    );
}
