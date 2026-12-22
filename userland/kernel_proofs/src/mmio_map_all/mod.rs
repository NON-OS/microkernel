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

//! A region is mapped whole or not at all: when one page fails, the pages
//! mapped before it are unmapped. The kernel map_all.rs.

#[path = "../../../../src/memory/mmio/manager/core/map_all.rs"]
mod map_all;

#[cfg(test)]
mod tests {
    use super::map_all::map_all;
    use std::cell::RefCell;

    /// Maps `count` pages with page `fail` refusing; returns the result and
    /// the pages still mapped afterwards.
    fn run(count: usize, fail: Option<usize>) -> (Result<(), usize>, Vec<usize>) {
        let mapped = RefCell::new(Vec::new());
        let r = map_all(
            count,
            |i| {
                if Some(i) == fail {
                    return Err(i);
                }
                mapped.borrow_mut().push(i);
                Ok(())
            },
            |i| mapped.borrow_mut().retain(|&p| p != i),
        );
        (r, mapped.into_inner())
    }

    #[test]
    fn every_page_is_mapped_when_none_fails() {
        assert_eq!(run(4, None), (Ok(()), vec![0, 1, 2, 3]));
        assert_eq!(run(0, None), (Ok(()), vec![]));
    }

    #[test]
    fn a_failed_page_leaves_nothing_mapped() {
        for fail in 0..5 {
            assert_eq!(run(5, Some(fail)), (Err(fail), vec![]), "page {fail} failed");
        }
    }

    #[test]
    fn pages_are_unmapped_last_first() {
        let order = RefCell::new(Vec::new());
        let r =
            map_all(3, |i| if i == 2 { Err(()) } else { Ok(()) }, |i| order.borrow_mut().push(i));
        assert_eq!(r, Err(()));
        assert_eq!(order.into_inner(), vec![1, 0]);
    }
}
