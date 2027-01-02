// NONOS Operating System (AGPL-3.0-or-later)
//! How far macOS is shrunk, and which backups count: the sizes in plain
//! numbers, and each limit from both sides.

use crate::area::{Area, AREAS};
use crate::disks::{fresh_backup, plan, whole, Partition};

const GIB: u64 = 1_073_741_824;
const MIB: u64 = 1_048_576;
/// 4 GiB, 1 GiB, 8 MiB and 128 GiB, and a MiB for each of the four.
const TAKE: u64 = 133 * GIB + 12 * MIB;

fn store(size: u64) -> Partition {
    let text = String::new;
    Partition { device: text(), size, content: text(), uuid: text() }
}

#[test]
fn the_areas_have_the_sizes_written_for_them() {
    assert_eq!(AREAS, [Area::Boot, Area::Store, Area::Plan, Area::Data]);
    assert_eq!(AREAS.map(Area::size), [4 * GIB, GIB, 8 * MIB, 128 * GIB]);
}

#[test]
fn macos_keeps_what_the_areas_and_their_gaps_do_not_take() {
    let size = 400 * GIB + 4096;
    assert_eq!(plan(&store(size), 200 * GIB, 0), Some(400 * GIB - TAKE));
    assert_eq!(plan(&store(size), TAKE, 0), Some(400 * GIB - TAKE));
    assert_eq!(plan(&store(size), TAKE - 1, 0), None);
}

#[test]
fn the_floor_is_kept_free_to_the_byte() {
    let s = store(400 * GIB);
    assert_eq!(plan(&s, TAKE + 50 * GIB, 50 * GIB), Some(400 * GIB - TAKE));
    assert_eq!(plan(&s, TAKE + 50 * GIB - 1, 50 * GIB), None);
}

#[test]
fn more_free_than_the_store_holds_is_refused_and_so_is_nothing_left() {
    let s = store(200 * GIB);
    assert_eq!(plan(&s, 200 * GIB, 0), Some(200 * GIB - TAKE));
    assert_eq!(plan(&s, 200 * GIB + 1, 0), None);
    assert_eq!(plan(&store(TAKE), TAKE, 0), None);
    assert_eq!(plan(&store(TAKE + MIB), TAKE, 0), Some(MIB));
}

#[test]
fn a_partition_is_on_the_disk_its_name_starts_with() {
    assert_eq!([whole("disk0s2"), whole("disk12s3")], ["disk0", "disk12"]);
    assert_eq!([whole("disk0"), whole("disk3s1s1")], ["disk0", "disk3s1"]);
}

#[test]
fn a_backup_counts_today_and_yesterday_and_only_once_done() {
    // 2026-03-01 at noon, after a February of 28 days.
    let noon = 20_513 * 86_400 + 43_200;
    for (name, fresh) in [
        ("2026-03-01-101112", true),
        ("2026-03-01-101112.backup", true),
        ("2026-02-28-235959", true),
        ("2026-02-27-235959", false),
        ("2026-03-02-000000", false),
        ("2026-03-01-101112.inprogress", false),
        ("2026-03-01-10111", false),
        ("2026-03-01", false),
        ("2026-03-01-101112-1", false),
        ("2026-00-01-101112", false),
        ("2026-13-01-101112", false),
        ("2026-03-00-101112", false),
        ("2026-02-32-101112", false),
        ("year-03-01-101112", false),
        ("2026-03-day-101112", false),
        ("", false),
    ] {
        assert_eq!(fresh_backup(&format!("/Volumes/b/{name}\n"), noon), fresh, "{name}");
    }
}
