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

//! The children of a directory of the package drive (`capsule_vfs`
//! `store/fdtable/children.rs`). The whole-path listing of /pkg stops at
//! `MAX_LIST_BYTES` and leaves the rest out with no error, so the children
//! of a drive directory page as any other: after a name, up to the first
//! that does not fit.

use nonos_libc::drive::set_drive;
use nonos_pkg_drive::pack::{Item, Source};
use nonos_pkg_drive::{testing::Anchor, Role};

use super::children_tests::names;
use crate::store::Store;

const PID: u32 = 7;
const MAX: usize = 65536;
const KIDS: usize = 600;

fn file() -> Item {
    Item::File { source: Source::Bytes(b"\x7fELF".to_vec()), mode: 0o755, sha256: None }
}

/// A drive whose `lib` holds 600 children, some 86 KiB of names: a file,
/// or a directory with a file in it, in turn. Every fifth name is long, and
/// the first page ends at a long one with room for a short one after it,
/// which a page that skipped instead of stopping would take. With them, the
/// entries the children of `/pkg/lib` must give.
fn wide() -> Vec<String> {
    let mut paths = vec![("lib".to_string(), Item::Dir { mode: 0o755 })];
    let mut want = Vec::new();
    for i in 0..KIDS {
        let at = format!("lib/c{i:04}{}", "x".repeat(if i % 5 == 0 { 240 } else { 100 }));
        if i % 2 == 0 {
            paths.push((at.clone(), file()));
            want.push(format!("/pkg/{at}"));
        } else {
            paths.push((at.clone(), Item::Dir { mode: 0o755 }));
            paths.push((format!("{at}/bin"), file()));
            want.push(format!("/pkg/{at}/"));
        }
    }
    let items: Vec<(&str, Item)> = paths.iter().map(|(p, i)| (p.as_str(), i.clone())).collect();
    set_drive(Some(Anchor::new(3).image(&items, Role::Packages, 1)));
    want
}

#[test]
fn a_drive_directory_past_one_listing_comes_whole_a_page_at_a_time() {
    let want = wide();
    let s = Store::new();
    let whole = names(&s.list("/pkg/lib", MAX, PID, false));
    assert!(!want.iter().all(|w| whole.contains(w)), "the whole listing drops children");
    let (mut got, mut after, mut pages) = (Vec::new(), None::<String>, 0);
    loop {
        let raw = s.children("/pkg/lib", MAX, PID, after.as_deref(), false);
        let page = names(&raw);
        let Some(last) = page.last() else { break };
        assert!(page.len() == want.len() - got.len() || raw.len() > MAX - 256, "short page");
        after = last.trim_end_matches('/').rsplit('/').next().map(String::from);
        got.extend(page);
        pages += 1;
        assert!(got.len() <= want.len(), "a child came twice");
    }
    assert_eq!(got, want);
    assert_eq!(pages, 2);
}

#[test]
fn the_drive_root_holds_its_own_children_and_is_a_child_of_the_root() {
    // `bin2` only begins as `bin` does: no child of it, by whole component.
    let dir = || Item::Dir { mode: 0o755 };
    let items = [("bin", dir()), ("bin/rustc", file()), ("bin2", dir()), ("bin2/a", file())];
    set_drive(Some(Anchor::new(3).image(&items, Role::Packages, 1)));
    let s = Store::new();
    assert_eq!(names(&s.children("/pkg", 4096, PID, None, false)), ["/pkg/bin/", "/pkg/bin2/"]);
    assert_eq!(names(&s.children("/pkg/bin/", 4096, PID, None, false)), ["/pkg/bin/rustc"]);
    assert!(names(&s.children("/pkg/bin", 4096, PID, Some("rustc"), false)).is_empty());
    assert!(names(&s.children("/", 4096, PID, None, false)).contains(&"/pkg/".to_string()));
    assert!(!names(&s.children("/", 4096, PID, Some("pkg"), false)).contains(&"/pkg/".to_string()));
}
