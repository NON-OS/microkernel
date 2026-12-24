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

//! The data volume's key, and what is made from it, wiped where a path of
//! the volume holds a copy of its own, read from src as it ships: from
//! where the copy is held to its wipe there is no return and no `?`, and
//! the answer is given only once the wipe is done. The values are never
//! read: only the code.

/// The file under src/fs/blockfs_volume, the function in it, where the copy
/// is held from, its last use, and its wipe.
const SITES: &[(&str, &str, &str, &str, &str)] = &[(
    "open_into.rs",
    "pub(in super::super) fn open_into(",
    "let (mut key, keyed) = match read_key_header()? {",
    "let done = mount_or_format(&key, plan, &keyed).map(|mount| install(v, plan, key, mount));",
    "secure_zero(&mut key);",
)];

fn read(file: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../src/fs/blockfs_volume")
        .join(file);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn at(text: &str, needle: &str, file: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("{file}: missing `{needle}`"))
}

#[test]
fn each_copy_of_the_key_is_wiped_on_every_way_out() {
    for &(file, scope, held, used, wipe) in SITES {
        let whole = read(file);
        let src = &whole[at(&whole, scope, file)..];
        let h = at(src, held, file);
        // Held once the statement that makes it has answered.
        let from = h + at(&src[h..], "};", file) + 2;
        let u = at(src, used, file);
        let w = at(src, wipe, file);
        assert!(from <= u && u < w, "{file}: the copy is used, then wiped");
        let span = &src[from..w];
        assert!(
            !span.contains("return") && !span.contains('?'),
            "{file}: a way out before the wipe"
        );
        let rest = src[w + wipe.len()..].trim_start().strip_prefix("done").map(str::trim_start);
        assert!(
            rest.is_some_and(|r| r.starts_with('}')),
            "{file}: the answer is given only after the wipe"
        );
    }
}
