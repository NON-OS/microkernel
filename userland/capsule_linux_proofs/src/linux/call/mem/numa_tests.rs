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

//! The NUMA policy a guest is told: the default one on node 0 alone, its
//! node mask written as Linux writes it, and a refusal where Linux refuses.

use core::cell::RefCell;

use super::numa::get_mempolicy;
use crate::linux::guest::memory::Memory;

const BASE: u64 = 0x1000;
const EINVAL: u64 = -22i64 as u64;
const EFAULT: u64 = -14i64 as u64;

struct Mem(RefCell<Vec<u8>>);

impl Memory for Mem {
    fn read_at(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        let from = at.wrapping_sub(BASE) as usize;
        self.0.borrow().get(from..from.saturating_add(len)).map(<[u8]>::to_vec)
    }

    fn write_at(&self, at: u64, bytes: &[u8]) -> i64 {
        let from = at.wrapping_sub(BASE) as usize;
        match self.0.borrow_mut().get_mut(from..from.saturating_add(bytes.len())) {
            Some(to) => {
                to.copy_from_slice(bytes);
                bytes.len() as i64
            }
            None => -14,
        }
    }
}

#[test]
fn the_policy_is_the_default_one_on_an_empty_mask() {
    let m = Mem(RefCell::new(vec![0xAA; 64]));
    assert_eq!(get_mempolicy(&m, BASE, BASE + 8, 65, 0), 0);
    assert_eq!(m.read_at(BASE, 4), Some(vec![0; 4]));
    assert_eq!(m.read_at(BASE + 8, 8), Some(vec![0; 8]));
    assert_eq!(m.read_at(BASE + 16, 1), Some(vec![0xAA]), "no more than the mask's words");
}

#[test]
fn the_nodes_allowed_are_node_zero_alone() {
    let m = Mem(RefCell::new(vec![0xAA; 64]));
    assert_eq!(get_mempolicy(&m, 0, BASE, 129, 1 << 2), 0);
    assert_eq!(m.read_at(BASE, 16).unwrap()[..2], [1, 0]);
}

#[test]
fn what_linux_refuses_is_refused() {
    let m = Mem(RefCell::new(vec![0xAA; 64]));
    assert_eq!(get_mempolicy(&m, 0, BASE, 65, 1 << 3), EINVAL, "an unknown flag");
    assert_eq!(get_mempolicy(&m, 0, BASE, 65, (1 << 2) | 1), EINVAL, "mems allowed with more");
    assert_eq!(get_mempolicy(&m, 0, BASE, 1, 0), EINVAL, "a mask of no bits");
    assert_eq!(get_mempolicy(&m, 0, BASE, 4096 * 8 + 1, 0), EINVAL, "a mask past a page");
    assert_eq!(get_mempolicy(&m, 0x9000, 0, 0, 0), EFAULT, "a mode nobody holds");
}
