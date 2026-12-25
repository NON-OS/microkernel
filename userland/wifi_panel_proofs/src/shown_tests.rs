// NONOS Operating System (AGPL-3.0-or-later)
//! A network's name as Settings shows it (nonos_wifi_client/src/shown.rs),
//! from an access point that names itself to deceive or to break the page:
//! a newline, an escape sequence, a direction override, a mark of no width,
//! octets that are not UTF-8. Each such is a `?`, so nothing hides, moves
//! or turns what is drawn; a letter of any script is kept as it is; the
//! shown name is never longer than the name. The same through the scan
//! reply's parser, and over random names: a quick run here, and as long as
//! `NONOS_SHOWN_FUZZ_SECS` asks (600 for the ten-minute run).

use std::time::{Duration, Instant};

use crate::wifi::parse_scan;
use crate::wifi::shown::ShownName;

fn shown(name: &[u8]) -> String {
    ShownName::of(name).as_str().to_owned()
}

/// Whether `c` would move, hide or turn text.
fn unshown(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}')
        || c == '\u{FEFF}'
}

#[test]
fn a_hostile_name_shows_every_trick_as_a_question_mark() {
    for (name, want) in [
        ("Home\n", "Home?"),
        ("Home\r\nFree WiFi", "Home??Free WiFi"),
        ("Home\x1b[2J\x1b[H", "Home?[2J?[H"),
        ("Bank\u{202E}gnikool", "Bank?gnikool"),
        ("Ho\u{200B}me", "Ho?me"),
        ("\u{FEFF}Home", "?Home"),
        ("Home\u{2066}x\u{2069}", "Home?x?"),
        ("\0\0\0", "???"),
        ("tab\there", "tab?here"),
        ("no\u{A0}break", "no break"),
        ("Caf\u{E9}", "Caf\u{E9}"),
        ("\u{65E5}\u{672C}\u{8A9E}", "\u{65E5}\u{672C}\u{8A9E}"),
        ("\u{1F600} fun", "\u{1F600} fun"),
    ] {
        assert_eq!(shown(name.as_bytes()), want, "{name:?}");
    }
    assert_eq!(shown(&[0xff, b'A', 0xc3]), "?A?", "octets that are no UTF-8");
    assert_eq!(shown(&[0xe2, 0x80]), "?", "a letter cut short");
    assert!(ShownName::of(b"   ").is_blank() && ShownName::of(b"").is_blank(), "hidden");
    assert!(!ShownName::of(b"\0").is_blank(), "a name of a NUL is shown as one");
    let longest = [b'x'; 32];
    assert_eq!(shown(&longest).len(), 32, "a whole 32-byte name kept");
    assert_eq!(shown(&[b'y'; 40]).len(), 32, "past 32 bytes, not read");
}

#[test]
fn hostile_names_through_the_scan_reply_are_shown_safely() {
    let names: [&[u8]; 4] = [b"Home\n\x1b[31m", "Bank\u{202E}".as_bytes(), &[0xff; 32], b"ok"];
    let mut reply = vec![names.len() as u8];
    for n in names {
        reply.extend_from_slice(&[60, 1, n.len() as u8]);
        reply.extend_from_slice(n);
    }
    let mut seen = Vec::new();
    assert_eq!(parse_scan(&reply, |net| seen.push(shown(net.ssid()))), 4);
    assert_eq!(seen, ["Home??[31m", "Bank?", &"?".repeat(32), "ok"]);
}

/// What holds of any name: text that reads back, no character that would
/// move or hide what follows, no longer than the name, shown again the
/// same, and a name of plain letters shown as it is.
fn holds(name: &[u8]) {
    let once = ShownName::of(name);
    let s = once.as_str();
    assert!(s.len() <= name.len().min(32), "{name:?} grew to {s:?}");
    assert!(!s.chars().any(unshown), "{name:?} shows {s:?}");
    assert_eq!(ShownName::of(s.as_bytes()), once, "{name:?}: shown again, the same");
    if let Ok(plain) = core::str::from_utf8(&name[..name.len().min(32)]) {
        if !plain.chars().any(|c| unshown(c) || c.is_whitespace()) {
            assert_eq!(s, plain, "plain letters kept");
        }
    }
}

/// A small fixed generator, so each run feeds the same names.
fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// A name of 0 to 40 octets: random bytes, or pieces of UTF-8 that hold
/// the characters a hostile name would use.
fn name(seed: &mut u64) -> Vec<u8> {
    const PIECES: [&str; 10] = [
        "a",
        "\u{E9}",
        "\u{65E5}",
        "\u{1F600}",
        "\n",
        "\u{202E}",
        "\u{200B}",
        "\u{2066}",
        " ",
        "\u{A0}",
    ];
    let len = (next(seed) % 41) as usize;
    let mut out = Vec::with_capacity(len + 4);
    while out.len() < len {
        match next(seed) % 3 {
            0 => out.push(next(seed) as u8),
            _ => out.extend_from_slice(PIECES[(next(seed) % 10) as usize].as_bytes()),
        }
    }
    out
}

#[test]
fn random_names_are_always_shown_safely() {
    let secs = std::env::var("NONOS_SHOWN_FUZZ_SECS").ok().and_then(|s| s.parse().ok());
    let until = Instant::now() + Duration::from_secs(secs.unwrap_or(0));
    let mut seed = 0x0057_15ad_u64 ^ secs.unwrap_or(0);
    let (mut runs, mut reply) = (0u64, Vec::with_capacity(1 + 255 * 35));
    loop {
        let n = name(&mut seed);
        holds(&n);
        // The same name in a scan reply, among others cut short or not.
        reply.clear();
        reply.push(3);
        for _ in 0..3 {
            reply.extend_from_slice(&[40, 1, n.len().min(255) as u8]);
            reply.extend_from_slice(&n);
        }
        reply.truncate((next(&mut seed) as usize) % (reply.len() + 1));
        parse_scan(&reply, |net| holds(net.ssid()));
        runs += 1;
        if runs >= 200_000 && Instant::now() >= until {
            break;
        }
    }
    if secs.is_some() {
        println!("shown names: {runs} names, every one shown safely");
    }
}
