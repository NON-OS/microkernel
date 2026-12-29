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

//! The boot disk kept past a driver that cannot say yet
//! (src/hardware/block_device/boot_walk_rule.rs `early`): only when the
//! loader named its partition, only the one disk asked whose checked table
//! holds it, and only when every group and disk behind the waiting driver
//! can say. Groups in the order the block layer asks them: the stick,
//! NVMe, SATA, then virtio-blk.

use super::boot_class::GroupClass::{self, Ask, Skip, Unknown};
use super::boot_row_rule::RowClass::{self, Empty, Keep, NotIt, Other, Unread};
use super::boot_walk_rule::Step;
use super::boot_walk_rule_tests::walk_as;
use super::BlockDeviceError as E;

const WAITING: GroupClass = Unknown { terminal: false };
const NAMED: bool = true;

/// Groups as the walk is given them: class, departed, disks.
type Groups<'a> = &'a [(GroupClass, bool, &'a [(u8, RowClass<char>)])];

// The installed disk on virtio-blk behind a SATA driver still walking its
// empty ports: kept at once, as on the first start from an installed disk.
#[test]
fn the_installed_disk_is_kept_while_sata_still_decides() {
    let (end, asked) = walk_as(
        &[
            (Skip, false, &[]),
            (Skip, false, &[]),
            (WAITING, false, &[(3, Keep('s'))]),
            (Ask, false, &[(4, Keep('v'))]),
        ],
        NAMED,
    );
    assert_eq!(end, Step::Match(4, 'v'));
    assert_eq!(asked, [4], "nothing behind the waiting driver itself is asked");
}

// Installed on NVMe, which is asked before SATA: kept as before.
#[test]
fn an_installed_nvme_disk_needs_no_wait_for_sata() {
    let end = walk_as(
        &[(Skip, false, &[]), (Ask, false, &[(2, Keep('n'))]), (WAITING, false, &[])],
        NAMED,
    );
    assert_eq!(end.0, Step::Match(2, 'n'));
}

// A SATA driver known to hold nothing is passed over, as before; one that
// cannot say yet and holds nothing waits no longer for the disk behind it.
#[test]
fn an_empty_sata_controller_holds_nothing_back() {
    let virtio: &[(u8, _)] = &[(4, Other('o')), (5, Keep('v'))];
    assert_eq!(walk_as(&[(Skip, false, &[]), (Ask, false, virtio)], NAMED).0, Step::Match(5, 'v'));
    assert_eq!(
        walk_as(&[(WAITING, false, &[]), (Ask, false, virtio)], NAMED).0,
        Step::Match(5, 'v')
    );
}

// Two disks behind the waiting driver hold the partition the loader names:
// neither is kept early, and the walk waits as before.
#[test]
fn a_twin_seen_with_it_keeps_the_wait() {
    let twins: &[(u8, _)] = &[(4, Keep('v')), (5, Keep('w'))];
    assert_eq!(
        walk_as(&[(WAITING, false, &[]), (Ask, false, twins)], NAMED).0,
        Step::Pending(None)
    );
    let apart = [
        (WAITING, false, &[][..]),
        (Ask, false, &[(4, Keep('v'))][..]),
        (Ask, false, &[(5, Keep('w'))][..]),
    ];
    assert_eq!(walk_as(&apart, NAMED).0, Step::Pending(None));
}

// A twin behind the driver that could not say, once it says: a walk then
// would end at that driver's disk, which is asked first. No walk runs once
// a disk is kept (select.rs, boot_pass.rs ask the kept disk first), so the
// disk kept early stays the boot disk and the twin is never taken for it.
#[test]
fn a_twin_arriving_later_is_never_switched_to() {
    let first = walk_as(&[(WAITING, false, &[]), (Ask, false, &[(4, Keep('v'))])], NAMED).0;
    assert_eq!(first, Step::Match(4, 'v'));
    let later =
        walk_as(&[(Ask, false, &[(3, Keep('s'))]), (Ask, false, &[(4, Keep('v'))])], NAMED).0;
    assert_eq!(later, Step::Match(3, 's'), "a walk would end at the twin");
    let select = include_str!("../../../../../src/hardware/block_device/select.rs");
    let pass = include_str!("../../../../../src/hardware/block_device/boot_pass.rs");
    for (name, src) in [("select", select), ("boot_pass", pass)] {
        let kept = src.find("usable()").expect(name);
        assert!(kept < src.find("match walk()").expect(name), "{name}: the kept disk first");
    }
}

// A loader that named no partition: any NONOS disk would do, so nothing is
// kept past a driver that cannot say, and nothing behind it is asked.
#[test]
fn with_no_partition_named_the_walk_waits_as_before() {
    let (end, asked) = walk_as(&[(WAITING, false, &[]), (Ask, false, &[(4, Keep('v'))])], false);
    assert_eq!((end, asked.len()), (Step::Pending(None), 0));
}

// Anything behind the waiting driver that cannot say keeps the wait: a disk
// that cannot be read, a driver that cannot say or has left, the boot disk
// without its places, or no disk that holds the partition.
#[test]
fn anything_undecided_behind_it_keeps_the_wait() {
    let keep: &[(u8, _)] = &[(9, Keep('v'))];
    let cases: [Groups; 6] = [
        &[(WAITING, false, &[]), (Ask, false, &[(4, Unread(E::NotReady))]), (Ask, false, keep)],
        &[(WAITING, false, &[]), (WAITING, false, &[]), (Ask, false, keep)],
        &[(WAITING, false, &[]), (Unknown { terminal: true }, false, &[]), (Ask, false, keep)],
        &[(WAITING, false, &[]), (Ask, true, &[(4, NotIt)]), (Ask, false, keep)],
        &[(WAITING, false, &[]), (Ask, false, &[(4, Empty)]), (Ask, false, keep)],
        &[(WAITING, false, &[]), (Ask, false, &[(4, Other('o')), (5, NotIt)])],
    ];
    for (i, groups) in cases.iter().enumerate() {
        assert_eq!(walk_as(groups, NAMED).0, Step::Pending(None), "case {i}");
    }
}

// The block layer walks with whether the loader named its partition, so a
// loader with none is never kept early.
#[test]
fn the_walk_is_told_whether_the_loader_named_its_partition() {
    let walk = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
    assert!(walk.contains("let boot = partition();"));
    assert!(walk.contains("walk_rule(groups, boot.is_some())"));
}
