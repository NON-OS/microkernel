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

//! Where the capsule takes and gives back the pages of a box's memory
//! ceiling, as it ships: every way a guest gets pages is charged before
//! they are mapped, and every way it loses them gives them back.

use std::path::Path;

const SRC: &str = "../capsule_linux/src/linux";

fn flat(rel: &str) -> String {
    let text =
        std::fs::read_to_string(Path::new(SRC).join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    text.split_whitespace().collect()
}

fn before(text: &str, first: &str, then: &str) -> bool {
    match (text.find(first), text.find(then)) {
        (Some(a), Some(b)) => a < b,
        _ => false,
    }
}

#[test]
fn map_commit_and_map_like_take_before_they_map_and_give_back_on_failure() {
    for (file, take) in [
        ("guest/mem_map.rs", "letSome(add)=self.take_span(start,span)else{return-errno::ENOMEM;};"),
        ("guest/mem_commit.rs", "letSome(add)=self.take_span(at,len)else{return-errno::ENOMEM;};"),
        (
            "guest/mem_like.rs",
            "add=matchself.take_span(at,len){Some(add)=>add,None=>return-errno::ENOMEM,};",
        ),
    ] {
        let f = flat(file);
        assert!(before(&f, take, "map_span("), "{file}: taken before it is mapped");
        assert!(
            f.contains("ifrc<0{crate::linux::boxed::give_pages(add);returnrc;}"),
            "{file}: failure"
        );
        assert!(f.contains("self.pages.add(add);0}"), "{file}: held once mapped");
    }
    let charge = flat("guest/mem_charge.rs");
    assert!(charge.contains(
        "letadd=to_back(&self.regions,at,len);crate::linux::boxed::take_pages(add).then_some(add)"
    ));
}

#[test]
fn munmap_gives_back_what_it_took_away() {
    let f = flat("guest/mem_unmap.rs");
    assert!(before(&f, "letfreed=self.held_in(start,span);", "self.drop_frames(start,span)"));
    assert!(f.contains("self.regions=kept;self.pages.give(freed);"));
}

#[test]
fn a_fork_takes_its_copy_first_and_a_child_not_made_gives_it_back() {
    let f = flat("call/spawn/fork_child.rs");
    assert!(before(
        &f,
        "if!crate::linux::boxed::take_pages(guest.pages.bytes()){returnErr(errno::fail(errno::ENOMEM));}letcopy=HeldPages::taken(guest.pages.bytes());",
        "mk_foreign_fork_at(",
    ));
    assert!(f.contains("letmutstate=guest.fork_state(child);state.pages=copy;"));
    assert!(
        !flat("guest/fork_state.rs").contains("pages"),
        "only fork_child gives a child its pages"
    );
}

#[test]
fn exec_and_every_end_of_a_guest_give_its_pages_back() {
    assert!(flat("call/spawn/exec_clear.rs")
        .contains("guest.memfd_spans.clear();guest.pages.give_all();"));
    let held = flat("guest/held_pages.rs");
    assert!(held.contains("implDropforHeldPages{fndrop(&mutself){self.give_all();}}"));
    assert!(held.contains(
        "letbytes=bytes.min(self.0);self.0-=bytes;crate::linux::boxed::give_pages(bytes);"
    ));
}

#[test]
fn the_armed_box_holds_its_preset_s_ceiling_with_the_private_quota_aside() {
    let state = flat("boxed/state.rs");
    assert!(state.contains("letaside=crate::linux::file::declared::PRIVATE;"));
    // The ceiling the box word named, else its preset's.
    assert!(state.contains("letceiling=super::memory::ceiling_of(policy.memory,policy.preset);"));
    assert!(state.contains("super::memory::Ledger::new(ceiling,aside);"));
    let pages = flat("boxed/pages.rs");
    assert!(pages
        .contains("letSome(a)=armed.as_mut()else{returntrue};ifa.memory.take(bytes){returntrue;}"));
    assert!(pages.contains("ifletSome(a)=BOX.0.borrow_mut().as_mut(){a.memory.give(bytes);}"));
    // A refused take is the report's memory kind, with what was asked.
    let (refused, noted) = (
        pages.find("ifa.memory.take(bytes){returntrue;}").unwrap(),
        pages.find("a.tally.note(super::kind::Kind::Memory,example.as_bytes());").unwrap(),
    );
    assert!(refused < noted);
}

/// Every source file under `dir`, relative to SRC.
fn walk(dir: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p.strip_prefix(SRC).unwrap().to_string_lossy().into_owned());
        }
    }
}

#[test]
fn pages_reach_a_guest_through_the_charged_paths_alone() {
    let mut files = Vec::new();
    walk(Path::new(SRC), &mut files);
    let mut peer_map: Vec<_> =
        files.iter().filter(|f| flat(f).contains("mk_peer_map(")).cloned().collect();
    peer_map.sort();
    assert_eq!(
        peer_map,
        ["call/spawn/fork_copy.rs", "guest/mem_span.rs"],
        "a new way to back a span"
    );
    let mut spans: Vec<_> =
        files.iter().filter(|f| flat(f).contains("map_span(self.pid")).cloned().collect();
    spans.sort();
    assert_eq!(spans, ["guest/mem_commit.rs", "guest/mem_like.rs", "guest/mem_map.rs"]);
}
