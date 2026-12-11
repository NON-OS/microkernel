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

/*
 * The register of the MMIO manager accesses found the region holding `va` and
 * then checked `offset` against the size of the region as if `va` were its
 * base: an access starting inside a region and ending past it passed. Each
 * access is now placed against the region by its address. The kernel
 * span.rs.
 */

#[path = "../../../../src/memory/mmio/types/span.rs"]
mod span;

#[cfg(test)]
mod tests {
    use super::span::{fit, Fit};

    const BASE: u64 = 0xFFFF_9000_0000_0000;
    const LEN: u64 = 0x1000;

    #[test]
    fn an_access_is_inside_only_when_all_of_it_is() {
        assert_eq!(fit(BASE, LEN, BASE, 4), Fit::Inside);
        assert_eq!(fit(BASE, LEN, BASE + LEN - 8, 8), Fit::Inside);
        assert_eq!(fit(BASE, LEN, BASE - 4, 4), Fit::Outside);
        assert_eq!(fit(BASE, LEN, BASE + LEN, 1), Fit::Outside);
    }

    /// The case that passed before: `va` at BASE + 0xFF0 is in the region,
    /// and offset 0x10 is under its size, but the access lands at its end.
    #[test]
    fn an_access_running_off_the_end_is_outside() {
        assert_eq!(fit(BASE, LEN, BASE + 0xFF0 + 0x10, 4), Fit::Outside);
        assert_eq!(fit(BASE, LEN, BASE + LEN - 4, 8), Fit::Outside);
    }

    #[test]
    fn a_misaligned_or_overflowing_access_is_refused() {
        assert_eq!(fit(BASE, LEN, BASE + 2, 4), Fit::Misaligned);
        assert_eq!(fit(BASE, LEN, BASE + 4, 8), Fit::Misaligned);
        assert_eq!(fit(u64::MAX - 7, 16, u64::MAX - 3, 8), Fit::Outside);
    }
}
