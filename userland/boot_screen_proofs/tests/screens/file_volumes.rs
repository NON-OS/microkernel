// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The loader reads its files through volume roots opened once a boot, by a
//! GET_PROTOCOL borrow: an EXCLUSIVE open stops every driver that holds the
//! file system (UEFI OpenProtocol), on every volume and for every file.

use std::path::Path;

use boot_screen_proofs::loader::file::volume_rule::{stale, ERROR_BIT};

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-bootloader/src");

fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(SRC).join(rel)).expect("the loader source")
}

fn code(text: &str) -> String {
    text.lines()
        .filter(|l| {
            let t = l.trim_start();
            !(t.starts_with("//") || t.starts_with('*') || t.starts_with("/*"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn body<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text.find(&format!("fn {name}")).unwrap_or_else(|| panic!("fn {name}"));
    let end = text[at..].find("\n}\n").map_or(text.len(), |e| at + e + 3);
    &text[at..end]
}

#[test]
fn no_file_read_opens_a_file_system_exclusively() {
    for file in ["loader/file/load.rs", "loader/file/volumes.rs"] {
        assert!(!code(&read(file)).contains("open_protocol_exclusive"), "{file} opens exclusively");
    }
    let volumes = code(&read("loader/file/volumes.rs"));
    let open = body(&volumes, "open_root");
    assert!(open.contains("open_protocol::<SimpleFileSystem>"), "{open}");
    assert!(open.contains("OpenProtocolAttributes::GetProtocol"), "{open}");
}

#[test]
fn a_volume_is_opened_only_when_not_opened_before() {
    let volumes = code(&read("loader/file/volumes.rs"));
    let first = body(&volumes, "first_root");
    let guard = first
        .find("if !roots.0.iter().any(|(h, _)| *h == handle)")
        .expect("the opened ones asked first");
    let open = first.find("open_root(bs, handle)").expect("a root opened");
    let kept = first.find("roots.0.push((handle, root))").expect("a root kept");
    assert!(guard < open && open < kept, "a root is opened before it is looked up:\n{first}");
    assert_eq!(first.matches("open_root(").count(), 1, "a root opened on another path");
    assert!(volumes.contains("static ROOTS: Mutex<Roots>"), "the roots are kept a boot");
    assert!(
        first.contains("own_first(bs, &handles)"),
        "the loader volume is no longer asked first"
    );
}

#[test]
fn every_file_search_goes_through_the_kept_roots() {
    let load = code(&read("loader/file/load.rs"));
    for name in ["find_and_read", "file_exists"] {
        let b = body(&load, name);
        assert!(b.contains("first_root(bs,"), "{name} opens its own volumes:\n{b}");
        assert!(!b.contains("open_volume"), "{name} opens a volume:\n{b}");
    }
}

#[test]
fn only_an_answer_about_the_media_makes_a_root_stale() {
    for code in [7, 10, 12, 13] {
        assert!(stale(ERROR_BIT | code), "{code} keeps a stale root");
        assert!(!stale(code), "{code} without the error bit is a warning");
    }
    // NOT_FOUND, ACCESS_DENIED, INVALID_PARAMETER, WRITE_PROTECTED, SUCCESS.
    for status in [ERROR_BIT | 14, ERROR_BIT | 15, ERROR_BIT | 2, ERROR_BIT | 8, 0] {
        assert!(!stale(status), "{status:#x} drops a root that still answers");
    }
}

#[test]
fn a_stale_root_is_dropped_and_its_volume_asked_once_more() {
    let volumes = code(&read("loader/file/volumes.rs"));
    let first = body(&volumes, "first_root");
    assert!(
        first.contains("for fresh in [false, true] {"),
        "a stale root is not asked again:\n{first}"
    );
    let stale_arm = first.find("Err(e) if stale(e.status().0) => {").expect("a stale answer read");
    let dropped = first.find("roots.0.swap_remove(at);").expect("a stale root dropped");
    let last = first.find("if fresh {").expect("the volume asked once more");
    assert!(stale_arm < dropped && dropped < last, "{first}");
    assert!(
        first.contains("match ask(&mut roots.0[at].1, fresh) {"),
        "ask is not told its last answer"
    );
    let load = code(&read("loader/file/load.rs"));
    let search = body(&load, "find_and_read");
    assert!(
        search.contains("Err(FileLoadError::ReadFailed) if !last => Err(Status::DEVICE_ERROR.into()),"),
        "a read failing through a kept root does not open it again, or the last one is lost:\n{search}"
    );
}
