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

//! A file the firmware reads is named before the read and again every ten
//! seconds while it runs, by a timer callback that takes no lock and asks
//! for no memory.

use std::path::Path;

use boot_screen_proofs::loader::file::reading_line::{line, LINE_MAX, NAME_MAX};

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-bootloader/src");

fn said(name: &str, secs: u32) -> String {
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut out = [0u16; LINE_MAX];
    let n = line(&wide, secs, &mut out);
    assert_eq!(out[n - 1], 0, "the line ends in a NUL");
    String::from_utf16(&out[..n - 1]).expect("UCS-2")
}

#[test]
fn the_line_names_the_file_and_the_seconds() {
    assert_eq!(
        said("\\EFI\\nonos\\bootloader.trailer", 40),
        "reading \\EFI\\nonos\\bootloader.trailer, 40 s\r\n"
    );
    assert_eq!(said("a", 0), "reading a, 0 s\r\n");
    assert_eq!(said("a", u32::MAX), "reading a, 4294967295 s\r\n");
}

#[test]
fn a_long_name_is_cut_and_says_so_and_never_overruns() {
    for len in [NAME_MAX - 1, NAME_MAX, NAME_MAX + 1, 4 * NAME_MAX] {
        let name = "x".repeat(len);
        let got = said(&name, u32::MAX);
        let shown = got.trim_start_matches("reading ").split(", ").next().unwrap().to_string();
        assert_eq!(shown.len(), len.min(NAME_MAX), "{len}");
        assert_eq!(shown.ends_with('.'), len > NAME_MAX, "{len}: a cut name ends in a full stop");
    }
}

#[test]
fn a_name_stops_at_its_nul() {
    let wide: Vec<u16> = "ab\0cd".encode_utf16().collect();
    let mut out = [0u16; LINE_MAX];
    let n = line(&wide, 1, &mut out);
    assert_eq!(String::from_utf16(&out[..n - 1]).unwrap(), "reading ab, 1 s\r\n");
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(SRC).join(rel)).expect("the loader source")
}

fn body<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text.find(&format!("fn {name}")).unwrap_or_else(|| panic!("fn {name}"));
    let end = text[at..].find("\n}\n").map_or(text.len(), |e| at + e + 3);
    &text[at..end]
}

#[test]
fn every_file_search_is_said_before_it_reads() {
    let load = read("loader/file/load.rs");
    let search = body(&load, "load_file_from_esp");
    assert!(search.contains("reading(bs, path, || find_and_read(bs, path))"), "{search}");
    let wrap = read("loader/file/reading.rs");
    let reading = body(&wrap, "reading<R>");
    let said = reading
        .find("log_info(\"file\", &alloc::format!(\"reading {path}\"))")
        .expect("said first");
    let armed = reading.find("TimerTrigger::Periodic(TICK)").expect("the count armed");
    let ran = reading.find("let out = read();").expect("the read");
    let closed = reading.find("bs.close_event(e)").expect("the event closed");
    assert!(said < armed && armed < ran && ran < closed, "{reading}");
}

#[test]
fn the_callback_takes_no_lock_and_asks_for_no_memory() {
    let wrap = read("loader/file/reading.rs");
    let tick = body(&wrap, "tick(");
    for word in ["lock(", "format!", "Vec", "String", "Box", "log_", "alloc::"] {
        assert!(!tick.contains(word), "the timer callback uses {word}:\n{tick}");
    }
    assert!(wrap.contains("Tpl::CALLBACK"), "the callback no longer runs at TPL_CALLBACK");
}
