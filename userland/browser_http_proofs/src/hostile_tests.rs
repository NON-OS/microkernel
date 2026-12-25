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

//! Hostile responses, each refused cleanly or shown as far as it is
//! sound: heads cut anywhere or past their cap, lengths too large or
//! unreadable, chunk sizes that are no size, codings that do not undo or
//! stack too deep, and bombs. Every one ends in its listed outcome, with
//! no panic, framing within the bytes that came, the error page's words
//! holding none of the response, and memory within a bound of its size.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use crate::browser::http::response::refusal::Refusal;
use crate::browser::http::response::{cut_short, frame_len, is_complete, read, Response};
use crate::vectors::{read as vector, response, zeros_deflate, PAGE};

/* Every seed carries this field; no word of a refusal may show it. */
const MARK: &str = "zqxj";

/* The most a response of `n` bytes may hold at once while it is read: a
body at the inflate cap, its UTF-8 (up to three bytes a byte) as it
grows from half again its size, and the raw bytes over again for a
chunked body and its coded layer. */
fn bound(n: usize) -> usize {
    6 * nonos_inflate::MAX_OUT + 2 * n + 64 * 1024
}

thread_local! {
    static NOW: Cell<usize> = const { Cell::new(0) };
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

/* Counts what this thread holds, so the peak of one read is its own. */
struct Counting;

// SAFETY: every call passes through to the system allocator unchanged;
// the counters are this thread's own and never allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note(l.size() as isize);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        note(-(l.size() as isize));
        System.dealloc(p, l)
    }
    /* A move holds both blocks for a moment: the new one counts first. */
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note(n as isize);
        note(-(l.size() as isize));
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

fn note(d: isize) {
    let _ = NOW.try_with(|now| {
        let v = now.get().saturating_add_signed(d);
        now.set(v);
        let _ = PEAK.try_with(|p| p.set(p.get().max(v)));
    });
}

/* What `read` makes of `raw`, and the most it held above where it began. */
fn measured(raw: &[u8]) -> (Result<Response, Refusal>, usize) {
    let base = NOW.with(Cell::get);
    PEAK.with(|p| p.set(base));
    let got = read(raw);
    (got, PEAK.with(Cell::get) - base)
}

fn seeds() -> Vec<(String, String, bool, Vec<u8>)> {
    let list = String::from_utf8(vector("hostile.txt")).unwrap();
    let rows = list.lines().map(|l| l.split(' ').map(String::from).collect::<Vec<_>>());
    rows.map(|w| {
        (w[0].clone(), w[1].clone(), w[2] == "complete", vector(&format!("hostile/{}.raw", w[0])))
    })
    .collect()
}

/* The name of an outcome as hostile.txt writes it. */
fn outcome(got: &Result<Response, Refusal>) -> String {
    match got {
        Ok(_) => String::from("page"),
        Err(why) => format!("{why:?}").split([' ', '{']).next().unwrap().to_string(),
    }
}

/* What every hostile response must hold, whatever it ends as. */
fn holds(name: &str, raw: &[u8]) -> Result<Response, Refusal> {
    let (got, peak) = measured(raw);
    assert!(peak <= bound(raw.len()), "{name}: held {peak} bytes for {} in", raw.len());
    if let Some(n) = frame_len(raw) {
        assert!(n <= raw.len(), "{name}: framed {n} of {}", raw.len());
    }
    let words = match &got {
        Err(why) => why.words(),
        Ok(_) => cut_short(raw).words(),
    };
    assert!(words.is_ascii() && words.ends_with('.'), "{name}: {words}");
    assert!(!words.contains(MARK) && !words.contains("X-"), "{name} shows the response: {words}");
    if let Ok(r) = &got {
        assert!(core::str::from_utf8(&r.body).is_ok(), "{name}: a page that is not UTF-8");
    }
    got
}

#[test]
fn every_hostile_seed_ends_as_listed() {
    let rows = seeds();
    let on_disk = std::fs::read_dir(crate::vectors::path("hostile")).unwrap().count();
    assert_eq!(rows.len(), on_disk, "a seed under vectors/hostile is not in hostile.txt");
    for (name, want, complete, raw) in rows {
        assert!(raw.windows(MARK.len()).any(|w| w == MARK.as_bytes()), "{name} has no mark");
        let got = holds(&name, &raw);
        assert_eq!(outcome(&got), want, "{name}");
        assert_eq!(is_complete(&raw), complete, "{name}: complete");
    }
}

#[test]
fn a_head_past_its_cap_is_refused_however_it_grows() {
    let fields: Vec<String> =
        (0..300).map(|i| format!("X-Pad-{i}: {}", "a".repeat(1000))).collect();
    let mut head = vec!["HTTP/1.1 200 OK", "Content-Type: text/html"];
    head.extend(fields.iter().map(String::as_str));
    let many = response(&head, PAGE);
    assert_eq!(holds("many fields", &many).err(), Some(Refusal::HeadTooLarge));
    let mut one = b"HTTP/1.1 200 OK\r\nX-Long: ".to_vec();
    one.resize(300 * 1024, b'b');
    assert_eq!(holds("one line", &one).err(), Some(Refusal::HeadTooLarge));
    assert!(is_complete(&one), "no byte after the cap can repair it");
}

#[test]
fn interim_responses_and_long_framing_lines_cost_only_their_length() {
    let mut raw = b"HTTP/1.1 103 Early Hints\r\nLink: </a>\r\n\r\n".repeat(2000);
    raw.extend(response(&["HTTP/1.1 200 OK", "Content-Length: 47"], PAGE));
    assert_eq!(holds("interim", &raw).unwrap().body, PAGE);
    let chunked = ["HTTP/1.1 200 OK", "Content-Type: text/html", "Transfer-Encoding: chunked"];
    let mut ext = format!("{:x};{}\r\n", PAGE.len(), "e".repeat(100_000)).into_bytes();
    ext.extend_from_slice(PAGE);
    ext.extend_from_slice(b"\r\n0\r\n\r\n");
    assert_eq!(holds("extension", &response(&chunked, &ext)).unwrap().body, PAGE);
    let mut tiny = Vec::new();
    for &b in &PAGE.repeat(200) {
        tiny.extend_from_slice(b"1\r\n");
        tiny.push(b);
        tiny.extend_from_slice(b"\r\n");
    }
    tiny.extend_from_slice(b"0\r\n\r\n");
    assert_eq!(
        holds("one-byte chunks", &response(&chunked, &tiny)).unwrap().body,
        PAGE.repeat(200)
    );
}

#[test]
fn a_bomb_is_refused_in_every_framing_and_stack() {
    /* 77 MB of zeros from 470 KB: the cap comes after a fiftieth of it. */
    let bomb = zeros_deflate(300_000);
    let mut chunked = Vec::new();
    for c in bomb.chunks(4096) {
        chunked.extend(format!("{:x}\r\n", c.len()).into_bytes());
        chunked.extend_from_slice(c);
        chunked.extend_from_slice(b"\r\n");
    }
    chunked.extend_from_slice(b"0\r\n\r\n");
    for (name, ct, te, body) in [
        ("page", "text/html", None, &bomb),
        ("image", "image/png", None, &bomb),
        ("chunked page", "text/html", Some("Transfer-Encoding: chunked"), &chunked),
        ("chunked image", "image/png", Some("Transfer-Encoding: chunked"), &chunked),
    ] {
        let ct = format!("Content-Type: {ct}");
        let mut head = vec!["HTTP/1.1 200 OK", &ct, "Content-Encoding: deflate"];
        head.extend(te);
        let raw = response(&head, body);
        assert_eq!(holds(name, &raw).err(), Some(Refusal::BadCoding), "{name}");
    }
}

#[test]
fn a_page_at_the_cap_transcodes_within_its_bound() {
    /* 6 MB of bytes that each become two or three in UTF-8, gzipped: the
    page is cut at the inflate cap and grows as it is transcoded. */
    for (charset, byte) in [("windows-1252", 0xE9u8), ("windows-1252", 0x80), ("shift_jis", 0xA1)] {
        let gz = gzip(&vec![byte; 6 << 20]);
        let ct = format!("Content-Type: text/html; charset={charset}");
        let raw = response(&["HTTP/1.1 200 OK", &ct, "Content-Encoding: gzip"], &gz);
        let r = holds(charset, &raw).expect("a big page is cut, not refused");
        assert!(r.body.len() > nonos_inflate::MAX_OUT, "{charset}: {} bytes", r.body.len());
    }
}

/* `data` as a gzip member of stored blocks: no compression, so the test
needs no encoder; the inflater reads it like any other. */
fn gzip(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 3];
    let mut blocks = data.chunks(65535).peekable();
    while let Some(b) = blocks.next() {
        out.push(u8::from(blocks.peek().is_none()));
        let n = b.len() as u16;
        out.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&(!n).to_le_bytes());
        out.extend_from_slice(b);
    }
    out
}

#[test]
fn a_utf8_page_with_stray_bytes_is_held_once_as_it_decodes() {
    /* 4 MB of UTF-8 with a byte that is not UTF-8 in every thousand: it
    reads as UTF-8 with each stray byte a U+FFFD, decoded into the page
    without a whole copy on the way. */
    let mut text = "<p>caf\u{e9} ".repeat(400_000).into_bytes();
    for i in (500..text.len()).step_by(1000) {
        text[i] = 0xFF;
    }
    let raw = response(&["HTTP/1.1 200 OK", "Content-Encoding: gzip"], &gzip(&text));
    let (got, peak) = measured(&raw);
    let body = got.expect("a page").body;
    assert_eq!(body, String::from_utf8_lossy(&text).as_bytes());
    let held = nonos_inflate::MAX_OUT + text.len() * 3 / 2 + raw.len() + 64 * 1024;
    assert!(peak <= held, "held {peak} bytes, more than {held}");
}
