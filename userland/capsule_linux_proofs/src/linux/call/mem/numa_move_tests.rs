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

//! On the one node a guest sees, migrate_pages moves nothing and refuses
//! what Linux refuses, and set_mempolicy_home_node takes node 0 alone.

use core::cell::RefCell;

use super::numa_move::{migrate_pages, set_mempolicy_home_node};
use crate::linux::guest::memory::Memory;

const BASE: u64 = 0x1000;
const EINVAL: u64 = -22i64 as u64;
const EFAULT: u64 = -14i64 as u64;
const EPERM: u64 = -1i64 as u64;
const OWN: u64 = 7;

struct Mem(RefCell<Vec<u8>>);

impl Memory for Mem {
    fn read_at(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        let from = at.wrapping_sub(BASE) as usize;
        self.0.borrow().get(from..from.saturating_add(len)).map(<[u8]>::to_vec)
    }

    fn write_at(&self, _at: u64, _bytes: &[u8]) -> i64 {
        -14
    }
}

fn masks(old: u64, new: u64) -> Mem {
    let mut b = old.to_le_bytes().to_vec();
    b.extend_from_slice(&new.to_le_bytes());
    Mem(RefCell::new(b))
}

#[test]
fn a_home_on_node_zero_is_taken() {
    assert_eq!(set_mempolicy_home_node(0x10000, 0x3000, 0, 0), 0);
    assert_eq!(set_mempolicy_home_node(0x10000, 0, 0, 0), 0, "an empty range");
    assert_eq!(set_mempolicy_home_node(0x10000, 1, 0, 0), 0, "a length is rounded up");
}

#[test]
fn a_home_linux_refuses_is_refused() {
    assert_eq!(set_mempolicy_home_node(0x10000, 0x1000, 1, 0), EINVAL, "node 1 is not online");
    assert_eq!(set_mempolicy_home_node(0x10001, 0x1000, 0, 0), EINVAL, "off a page");
    assert_eq!(set_mempolicy_home_node(0x10000, 0x1000, 0, 1), EINVAL, "flags");
    assert_eq!(set_mempolicy_home_node(u64::MAX & !0xFFF, 0x2000, 0, 0), EINVAL, "wraps");
}

#[test]
fn a_migration_of_its_own_pages_moves_none() {
    let m = masks(1, 1);
    assert_eq!(migrate_pages(&m, OWN, [0, 65, BASE, BASE + 8]), 0);
    assert_eq!(migrate_pages(&m, OWN, [OWN, 65, BASE, BASE + 8]), 0);
    assert_eq!(migrate_pages(&m, OWN, [0, 1, BASE, BASE + 8]), 0, "no bits read");
    assert_eq!(migrate_pages(&masks(0b110, 1), OWN, [0, 65, BASE, BASE + 8]), 0, "any old nodes");
}

#[test]
fn a_migration_linux_refuses_is_refused() {
    let m = masks(1, 1);
    assert_eq!(migrate_pages(&m, OWN, [OWN + 1, 65, BASE, BASE + 8]), EPERM, "another process");
    assert_eq!(migrate_pages(&masks(1, 0b10), OWN, [0, 65, BASE, BASE + 8]), EPERM, "node 1");
    assert_eq!(
        migrate_pages(&m, OWN, [0, 4096 * 8 + 1, BASE, BASE + 8]),
        EINVAL,
        "too long a mask"
    );
    assert_eq!(migrate_pages(&m, OWN, [0, 65, BASE + 64, BASE]), EFAULT, "unreadable old mask");
    assert_eq!(migrate_pages(&m, OWN, [0, 65, BASE, BASE + 64]), EFAULT, "unreadable new mask");
}
