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

//! ADR 0004, rules 1 and 2: a sender that is not a launcher has its four
//! lengths asked first, nothing read past them, over `OPEN_BYTES_MAX` or past
//! what one bucket could ever hold; a launcher is never charged.

use crate::fixtures::{path, put_artifacts, EXTS, NAME};
use crate::frame::{einval, reply};
use crate::gate_load::{load, open, put_elf, served, vfs_put, LAUNCHER, MIB};
use crate::mounts::caps_of::{asked, hold};
use crate::mounts::clock::set_ms;
use crate::protocol::EPERM;
use crate::server::load_budget::{LoadBudget, LOAD_BUDGET};
use crate::{clients::vfs, syscall, CAPS_OF_SPAWN_WINDOW as WINDOW};

#[test]
fn a_sender_without_spawn_window_asking_for_an_image_of_30_mib_is_eperm_with_no_read() {
    for held in [vec![(77, 0)], vec![]] {
        put_elf(30 * MIB);
        hold(&held);
        assert_eq!(load(open(77), &mut LoadBudget::new()), reply(EPERM, &[]));
        assert_eq!(asked(), [(77, WINDOW, 1234)], "the sender, at its message time");
        assert!(vfs::reads().is_empty() && syscall::take().is_empty(), "read or loaded");
    }
    put_elf(16 * MIB + 1);
    assert_eq!(load(open(77), &mut LoadBudget::new()), reply(EPERM, &[]), "one byte past");
    assert!(vfs::reads().is_empty());
}

// Two files of 16 MiB each are within OPEN_BYTES_MAX, but together cost more
// than the bucket ever holds, so no wait would serve them.
#[cfg(not(feature = "nonos-staged-load"))]
#[test]
fn a_set_that_costs_more_than_the_whole_budget_is_eperm_before_any_charge_or_read() {
    put_elf(16 * MIB);
    vfs_put(EXTS[1], 16 * MIB);
    let mut budget = LoadBudget::new();
    assert_eq!(load(open(77), &mut budget), reply(EPERM, &[]));
    assert_eq!(vfs::lookups().len(), 4, "the lengths, asked");
    assert!(vfs::reads().is_empty(), "read a set that can never fit");
    assert_eq!(budget.left(0), LOAD_BUDGET, "charged for a refused set");
}

// A certificate of 16 MiB is within OPEN_BYTES_MAX but past the record bound
// of the kernel, which would refuse it after the read: refused before it.
#[cfg(feature = "nonos-staged-load")]
#[test]
fn a_record_past_its_kernel_bound_is_eperm_before_any_charge_or_read() {
    put_elf(16 * MIB);
    vfs_put(EXTS[1], 64 * 1024 + 1);
    let mut budget = LoadBudget::new();
    assert_eq!(load(open(77), &mut budget), reply(EPERM, &[]));
    assert_eq!(vfs::lookups().len(), 2, "the lengths, asked up to the record");
    assert!(vfs::reads().is_empty(), "read a record the kernel refuses");
    assert_eq!(budget.left(0), LOAD_BUDGET, "charged for a refused set");
}

#[test]
fn a_launcher_is_never_charged_and_still_loads_with_the_budget_spent() {
    hold(&[(LAUNCHER.pid, WINDOW)]);
    let mut budget = LoadBudget::new();
    set_ms(5_000);
    put_elf(16 * MIB);
    for _ in 0..3 {
        assert_eq!(load(LAUNCHER, &mut budget), served());
    }
    assert_eq!(budget.left(5_000), LOAD_BUDGET, "a launcher was charged");
    assert!(budget.charge(5_000, LOAD_BUDGET));
    assert_eq!(load(LAUNCHER, &mut budget), served(), "a launcher waits on no budget");
}

#[test]
fn a_file_grown_between_stat_and_read_is_refused_never_read_past() {
    put_artifacts(NAME, None);
    vfs::grow_after_lookup(&path(NAME, EXTS[0]), vec![0xE1; 4 * MIB]);
    assert_eq!(load(open(77), &mut LoadBudget::new()), einval());
    assert!(syscall::take().is_empty(), "a grown file reached the load syscall");
    assert_eq!(vfs::reads()[0].2, 5, "the elf read one byte past its stat length");
    assert!(vfs::bytes_read() <= 44, "{} bytes read", vfs::bytes_read());
}

#[test]
fn a_directory_or_a_failed_lookup_is_einval_with_no_read() {
    for ext in EXTS {
        for dir in [true, false] {
            put_artifacts(NAME, None);
            if dir {
                vfs::put_dir(&path(NAME, ext));
            } else {
                vfs::fail_lookup(&path(NAME, ext));
            }
            assert_eq!(load(open(77), &mut LoadBudget::new()), einval(), "dir {dir}");
            assert!(vfs::reads().is_empty() && syscall::take().is_empty(), "dir {dir}");
        }
    }
}
