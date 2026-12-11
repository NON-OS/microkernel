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

const MUNMAP: &str = include_str!("../../../../src/syscall/microkernel/memory/munmap.rs");
const RANGE: &str = include_str!("../../../../src/syscall/microkernel/memory/va/unmap_range.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or(usize::MAX)
}

#[test]
fn the_range_counts_what_it_unmapped() {
    assert!(RANGE.contains("fn unmap_range(pid: u32, addr: u64, pages: u64) -> u64"));
    let ok = at(RANGE, "if let Ok(phys) = unmap_page(va) {");
    let count = at(RANGE, "gone += 1;");
    assert!(ok < count && count < usize::MAX, "a page counts once it is unmapped");
}

#[test]
fn munmap_books_and_logs_only_what_went() {
    let gone = at(MUNMAP, "let gone = unmap_range(pid, addr, pages);");
    let guard = at(MUNMAP, "if gone > 0 {");
    let cap = at(MUNMAP, "(gone * PAGE_SIZE as u64).min(length as u64)");
    let record = at(MUNMAP, "record_munmap(pid, unmapped, addr);");
    assert!(record < usize::MAX, "record_munmap is called");
    assert!(gone < guard && guard < cap && cap < record, "the record is inside the guard");
    assert_eq!(MUNMAP.matches("record_munmap(").count(), 1, "one call site");
}
