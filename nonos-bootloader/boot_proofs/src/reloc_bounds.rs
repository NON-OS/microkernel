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

//! The relocation bounds of the loader (src/loader/reloc/bounds.rs): a table read
//! or a target written only inside the placed image, at the width its type
//! names, mounted with the relocation types it reads.

#[path = "../../src/loader/reloc/bounds.rs"]
pub mod bounds;
#[allow(dead_code)]
#[path = "../../src/loader/reloc/types.rs"]
pub mod types;

#[cfg(test)]
mod tests {
    use super::bounds::{width, within};
    use super::types::reloc_type::*;

    const BASE: u64 = 0x10_0000;
    const LEN: u64 = 0x4000;

    #[test]
    fn inside_the_image_and_nowhere_else() {
        assert!(within(BASE, LEN, BASE, 8));
        assert!(within(BASE, LEN, BASE + LEN - 8, 8));
        assert!(!within(BASE, LEN, BASE + LEN - 7, 8), "a write across the image's end");
        assert!(!within(BASE, LEN, BASE - 1, 1), "below the base");
        assert!(!within(BASE, LEN, u64::MAX - 3, 8), "an address that wraps");
        assert!(!within(u64::MAX - 16, 64, u64::MAX - 8, 4), "an image that wraps");
        assert!(within(BASE, LEN, BASE + 4, 0));
    }

    #[test]
    fn each_applied_type_writes_its_own_width() {
        for t in [
            R_X86_64_RELATIVE,
            R_X86_64_64,
            R_X86_64_GLOB_DAT,
            R_X86_64_JUMP_SLOT,
            R_X86_64_IRELATIVE,
        ] {
            assert_eq!(width(t), Some(8));
        }
        assert_eq!(width(R_X86_64_32), Some(4));
        assert_eq!(width(R_X86_64_32S), Some(4));
        for t in [R_X86_64_NONE, R_X86_64_PC32, R_X86_64_PLT32] {
            assert_eq!(width(t), Some(0));
        }
        for t in [R_X86_64_COPY, R_X86_64_GOTPCREL, R_X86_64_16, R_X86_64_8, 99] {
            assert_eq!(width(t), None, "type {t} would be applied");
        }
    }

    #[test]
    fn every_target_within_the_image_for_random_offsets() {
        let mut s = 0x9E37_79B9u64;
        for _ in 0..10_000 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let off = s % (2 * LEN);
            let w = [0u64, 4, 8][(s >> 40) as usize % 3];
            let ok = within(BASE, LEN, BASE + off, w);
            assert_eq!(ok, off + w <= LEN);
        }
    }
}

#[cfg(test)]
const PROCESS: &str = include_str!("../../src/loader/reloc/process.rs");

/// Every table and every target is held to the image before it is touched.
#[test]
fn the_walk_checks_before_it_reads_or_writes() {
    let t = PROCESS.find("fn table(").expect("the table walk");
    let short = PROCESS[t..].find("if ctx.rela_ent < entry {").expect("a short stride refused") + t;
    let span = PROCESS[t..]
        .find("if !within(ctx.base_addr, ctx.image_len, at, size as u64) {")
        .expect("the table's span")
        + t;
    let read = PROCESS[t..].find("read_unaligned((at as *const u8)").expect("the entry read") + t;
    assert!(short < read && span < read);
    let a = PROCESS.find("fn apply_relocation(").expect("apply");
    let target = PROCESS[a..]
        .find("if !within(ctx.base_addr, ctx.image_len, target, w) {")
        .expect("the target")
        + a;
    let write = PROCESS[a..].find("unsafe {").expect("the write") + a;
    assert!(target < write);
    assert!(!PROCESS.contains("*target_ptr"), "a plain (aligned) dereference of a target");
}
