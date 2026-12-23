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

//! Every write into an x86_64 page-table entry goes through
//! `entry_store::store` and its window: no other kernel source under the
//! paging, MMU, C-bit walker or x86_64 paging trees assigns through a
//! dereference, into an indexed slot, or with a raw pointer write. The
//! kernel files are read as they stand.

use std::fs;
use std::path::{Path, PathBuf};

const TREES: [&str; 4] =
    ["memory/paging", "memory/mmu", "memory/encryption/walker", "arch/x86_64/paging"];
/// The store and the window it writes through under nonos-ro-page-tables.
const STORE: [&str; 2] = ["memory/paging/entry_store.rs", "memory/paging/table_window.rs"];
/// Writes in these trees that set no table word: a flags value, a counter,
/// the MMU's own state, the table pool's book of blocks.
const NOT_TABLES: [(&str, &str); 7] = [
    ("types/permissions/ops.rs", "*self = self.union(rhs);"),
    ("faults/demand_book.rs", "*c = Counter { group, pages: 1 };"),
    ("mmu/init.rs", "*self.protection_flags.lock() = protect::apply()?;"),
    ("mmu/init.rs", "*init_guard = true;"),
    ("mmu/page_tables.rs", "*self.current_cr3.lock() = root;"),
    ("paging/table_book.rs", "self.blocks[self.count] = base;"),
    ("paging/table_book.rs", "self.used[self.count] = [0; WORDS];"),
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("a source tree reads") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The text left of a plain `=` on the line, if it has one.
fn assigned(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    (0..b.len()).find_map(|i| {
        let next = b.get(i + 1).copied().unwrap_or(b' ');
        let prev = if i == 0 { b' ' } else { b[i - 1] };
        let plain = b[i] == b'=' && next != b'=' && next != b'>';
        (plain && !b"=!<>+-*/%&|^".contains(&prev)).then(|| line[..i].trim())
    })
}

/// Whether the line writes a word through a place, not a binding.
fn writes_a_slot(line: &str) -> bool {
    let code = line.trim();
    if code.starts_with("//") || code.starts_with('*') && !code.contains('=') {
        return false;
    }
    let raw = code.contains("write_volatile") || code.contains(".add(") && code.contains(".write(");
    raw || assigned(code).is_some_and(|lhs| {
        let binds = ["let ", "static ", "const "].iter().any(|k| lhs.contains(k));
        !binds && (lhs.starts_with('*') || lhs.ends_with(']'))
    })
}

fn writers() -> Vec<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    for t in TREES {
        sources(&src.join(t), &mut files);
    }
    assert!(files.len() > 100, "the trees are read: {}", files.len());
    let mut found = Vec::new();
    for f in files.iter().filter(|f| !STORE.iter().any(|s| f.ends_with(s))) {
        let text = fs::read_to_string(f).expect("a source reads");
        for (n, line) in text.lines().enumerate() {
            let known = NOT_TABLES.iter().any(|(f_, l)| f.ends_with(f_) && line.trim() == *l);
            if writes_a_slot(line) && !known {
                found.push(format!("{}:{}: {}", f.display(), n + 1, line.trim()));
            }
        }
    }
    found
}

#[test]
fn every_table_entry_write_is_the_store() {
    let found = writers();
    assert!(found.is_empty(), "a second writer:\n{}", found.join("\n"));
}

#[test]
fn the_matcher_sees_each_shape_of_write() {
    for w in ["*entry = 0;", "pml4[i] = 0;", "t.table(pa)[i] = x;", "p.add(i).write(0);"] {
        assert!(writes_a_slot(w), "{w}");
    }
    for r in ["let e = t[i];", "if a[i] == 0 {", "x.y = 1;", "flags |= W;", "// *e = 0;"] {
        assert!(!writes_a_slot(r), "{r}");
    }
}

#[test]
fn the_store_sets_the_word() {
    let mut slot = 0xdead_u64;
    super::entry_store::store(&mut slot, 0x1003);
    assert_eq!(slot, 0x1003);
}
