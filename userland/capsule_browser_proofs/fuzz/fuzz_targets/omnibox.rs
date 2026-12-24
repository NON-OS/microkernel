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

//! Any text in the address bar, typed and edited by any keys. Enter on it
//! does nothing only for blank text; an about: page is served without the
//! network; an address is either an http(s) URL that reads as itself and
//! is the same address when typed again (a bare host given plain http when
//! it is local or an onion service, https else), or another scheme the loader
//! refuses as no web address (javascript://, file://), never one it
//! loads; a search holds the text in its query so it reads back exactly,
//! with no byte that could start another parameter or a fragment. The line
//! editor keeps its text within MAX_LEN and its caret and anchor on
//! character boundaries inside it, whatever the keys.

#![no_main]

use capsule_browser_proofs::browser::omnibox::{classify, LineEdit, Nav, MAX_LEN};
use capsule_browser_proofs::browser::url::{parse, refusal};
use libfuzzer_sys::fuzz_target;

const SEARCH: &str = "https://search.example/?q=%s&t=nonos";

/// The text of a form query: '+' a space, %XX a byte.
fn decode(q: &str) -> Option<Vec<u8>> {
    let b = q.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' => {
                let hex = q.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 2;
            }
            c => out.push(c),
        }
        i += 1;
    }
    Some(out)
}

/// Whether a host the bar gave a scheme to is reached over plain http, as
/// the comments of classify_host.rs say: localhost, an IPv4 literal, a
/// one-label host with a port, or a .onion service; https for any other.
fn plain(auth: &str) -> bool {
    let (host, port) = match auth.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => (h, true),
        _ => (auth, false),
    };
    let lower = host.to_ascii_lowercase();
    let parts: Vec<&str> = host.split('.').collect();
    let ipv4 = parts.len() == 4
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.len() <= 3
                && p.bytes().all(|b| b.is_ascii_digit())
                && p.parse::<u8>().is_ok()
        });
    lower == "localhost"
        || lower.ends_with(".localhost")
        || lower.ends_with(".onion")
        || ipv4
        || (port && !host.contains('.'))
}

fn addressed(text: &str) {
    let typed = text.trim();
    match classify(text, SEARCH) {
        Nav::Nothing => assert!(typed.is_empty(), "{text:?} did nothing"),
        Nav::Internal(u) => {
            assert!(u.starts_with("about:"));
            assert!(
                typed.get(..6).is_some_and(|p| p.eq_ignore_ascii_case("about:")),
                "{text:?} -> {u:?}"
            );
        }
        Nav::Url(u) => match parse(&u) {
            Some(_) => {
                assert_eq!(
                    classify(&u, SEARCH),
                    Nav::Url(u.clone()),
                    "{u:?} typed again goes elsewhere"
                );
                assert!(u.ends_with(typed), "{text:?} -> {u:?}");
                if u.len() > typed.len() {
                    // A bare host was given a scheme: plain http for a local or onion host.
                    let auth = &typed[..typed.find(['/', '?', '#']).unwrap_or(typed.len())];
                    let want = if plain(auth) { "http://" } else { "https://" };
                    assert_eq!(&u[..u.len() - typed.len()], want, "{text:?} -> {u:?}");
                }
            }
            None => assert_eq!(refusal(&u), "not a web address", "{text:?} -> {u:?} is loaded"),
        },
        Nav::Search(s) => {
            assert!(!typed.is_empty());
            let q = s
                .strip_prefix("https://search.example/?q=")
                .and_then(|r| r.strip_suffix("&t=nonos"))
                .unwrap_or_else(|| panic!("{text:?} -> {s:?} left the template"));
            assert!(
                q.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~+%".contains(&b)),
                "{text:?} -> query {q:?}"
            );
            assert_eq!(decode(q).as_deref(), Some(typed.as_bytes()), "{text:?} -> query {q:?}");
        }
    }
}

fn holds(e: &LineEdit) {
    assert!(e.text.len() <= MAX_LEN);
    assert!(e.caret <= e.text.len() && e.anchor <= e.text.len());
    assert!(e.text.is_char_boundary(e.caret) && e.text.is_char_boundary(e.anchor));
}

fn edited(data: &[u8]) -> LineEdit {
    let mut e = LineEdit::new();
    let text = String::from_utf8_lossy(data);
    let mut chars = text.chars();
    let mut ops = data.iter();
    while let Some(&op) = ops.next() {
        let (word, extend) = (op & 0x10 != 0, op & 0x20 != 0);
        match op & 0x0f {
            0 | 1 | 2 => {
                if let Some(c) = chars.next() {
                    e.replace_selection(c.encode_utf8(&mut [0; 4]));
                }
            }
            3 => e.backspace(),
            4 => e.delete(),
            5 => e.backspace_word(),
            6 => e.delete_word(),
            7 => e.left(word, extend),
            8 => e.right(word, extend),
            9 => e.home(extend),
            10 => e.end(extend),
            11 => e.select_all(),
            12 => e.caret_to_end(),
            13 => e.replace_selection(&text.repeat(1 + (op as usize >> 4))),
            14 => e.set(&text),
            _ => {
                let before = e.text.clone();
                e.select_all();
                e.backspace();
                assert!(e.text.is_empty(), "{before:?} left {:?}", e.text);
            }
        }
        holds(&e);
    }
    e
}

fuzz_target!(|data: &[u8]| {
    addressed(&String::from_utf8_lossy(data));
    let e = edited(data);
    addressed(&e.text);
});
