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
//! The MMIO manager checked a register access against its region, dropped
//! its lock, then made the access: an unmap on another cpu in between left
//! the access faulting, or landing on whatever was mapped there next. Each
//! of the eight accesses now holds the lock from the check to past the
//! access, and unmap_mmio takes the same lock.

const READS: &str = include_str!("../../../src/memory/mmio/manager/io.rs");
const WRITES: &str = include_str!("../../../src/memory/mmio/manager/io_write.rs");
const API: &str = include_str!("../../../src/memory/mmio/manager/api.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn every_access_is_made_under_the_lock_it_was_checked_under() {
    for (file, kind, n) in [(READS, "read", 4), (WRITES, "write", 4)] {
        let f = flat(file);
        assert!(
            !f.contains("crate::smp::lock_responsive(&MMIO_MANAGER).validate_access"),
            "{kind}: lock dropped after the check"
        );
        assert!(!f.contains("MMIO_MANAGER.lock()"), "{kind}: a wait that answers no shootdown");
        let mut seen = 0;
        for body in f.split("pubunsafefn").skip(1) {
            let lock =
                body.find("letm=crate::smp::lock_responsive(&MMIO_MANAGER);").expect("locked");
            let check = body.find("m.validate_access(").expect("checked");
            let access = body.find(&format!("ops::{kind}")).expect("the access");
            let drop = body.find("drop(m);").expect("released");
            assert!(lock < check && check < access && access < drop, "{kind}");
            seen += 1;
        }
        assert_eq!(seen, n, "{kind}");
    }
    assert!(!flat(API).contains("MMIO_MANAGER.lock()"), "a wait that answers no shootdown");
    assert!(flat(API).contains("pubfnunmap_mmio(va:VirtAddr)->MmioResult<()>{crate::smp::lock_responsive(&MMIO_MANAGER).unmap_region(va)"));
}
