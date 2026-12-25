// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! How a host is shown (shell/host_shown.rs, shell/punycode.rs,
//! omnibox/notice.rs): one in doubt is spelled out in its ASCII form with
//! words that say why, any other is shown as written, and a title loses
//! every character that is not drawn or turns the text around.

use crate::browser::omnibox::geometry::notice_w;
use crate::browser::omnibox::notice::{notice, short_words, TRUNCATED};
use crate::browser::shell::host_shown::{host_shown, rest_span, url_shown, words, Doubt};
use crate::browser::shell::punycode::ascii_label;
use crate::browser::shell::site_label::{site, title};

#[test]
fn a_label_is_spelled_as_idna_spells_it() {
    for (label, ascii) in [
        ("bücher", "xn--bcher-kva"),
        ("пример", "xn--e1afmkfd"),
        ("中国", "xn--fiqs8s"),
        ("münchen", "xn--mnchen-3ya"),
        ("аррӏе", "xn--80ak6aa92e"),
        ("日本語テスト", "xn--zckzah9945czlbtz6h"),
        ("example", "example"),
    ] {
        assert_eq!(ascii_label(label).as_deref(), Some(ascii), "{label}");
    }
}

#[test]
fn a_name_of_one_alphabet_is_shown_as_written() {
    for host in [
        "example.com",
        "bücher.de",
        "пример.рф",
        "中国.cn",
        "日本語テスト.jp",
        "ελληνικά.gr",
        "xn--80ak6aa92e.com",
    ] {
        assert_eq!(host_shown(host), (host.into(), None), "{host}");
    }
}

#[test]
fn a_label_all_of_letters_that_pass_for_latin_is_spelled_out() {
    assert_eq!(host_shown("аррӏе.com"), ("xn--80ak6aa92e.com".into(), Some(Doubt::LookAlike)));
    assert_eq!(
        host_shown("АРРӀЕ.com"),
        ("xn--80ak6aa92e.com".into(), Some(Doubt::LookAlike)),
        "in capitals too"
    );
}

#[test]
fn alphabets_mixed_in_one_label_are_spelled_out() {
    assert_eq!(host_shown("рaypal.com"), ("xn--aypal-uye.com".into(), Some(Doubt::LookAlike)));
    assert_eq!(host_shown("gοogle.com").1, Some(Doubt::LookAlike), "a Greek omicron");
}

#[test]
fn letters_in_no_alphabet_a_name_is_written_in_are_spelled_out() {
    for host in
        ["lınkedin.com", "ｅｘａｍｐｌｅ.com", "example。com", "pay⁄pal.com", "e\u{301}xample.com"]
    {
        assert_eq!(host_shown(host).1, Some(Doubt::LookAlike), "{host}");
        assert!(host_shown(host).0.is_ascii(), "{host}");
    }
}

#[test]
fn a_hidden_or_turning_character_is_spelled_out_and_said_first() {
    assert_eq!(
        host_shown("ex\u{202E}lpmoc.com"),
        ("xn--exlpmoc-176c.com".into(), Some(Doubt::Hidden))
    );
    for c in ['\u{200B}', '\u{200D}', '\u{200F}', '\u{2066}', '\u{FEFF}', '\u{00AD}'] {
        let host = format!("рay{c}pal.com");
        assert_eq!(host_shown(&host).1, Some(Doubt::Hidden), "{:x}", c as u32);
    }
}

#[test]
fn only_the_host_of_an_address_is_spelled_out() {
    let s = url_shown("https://аррӏе.com:8443/аррӏе?q=аррӏе#аррӏе");
    assert_eq!(s.text, "https://xn--80ak6aa92e.com:8443/аррӏе?q=аррӏе#аррӏе");
    assert_eq!(s.doubt, Some(Doubt::LookAlike));
    for plain in [
        "https://example.com/path",
        "about:nonos",
        "https://пример.рф/",
        "https://пример.рф:8443/",
        "",
    ] {
        let s = url_shown(plain);
        assert_eq!((s.text.as_str(), s.doubt), (plain, None), "{plain}");
    }
}

#[test]
fn a_site_is_named_as_the_address_bar_shows_it() {
    assert_eq!(site("https://аррӏе.com/x"), "xn--80ak6aa92e.com");
    assert_eq!(title("", "https://аррӏе.com/x"), "xn--80ak6aa92e.com");
    assert_eq!(site("https://bücher.de/"), "bücher.de");
}

#[test]
fn a_title_loses_what_is_not_drawn_or_turns_the_text_around() {
    let url = "https://example.com/";
    assert_eq!(title("Invoice\u{202E}fdp.exe", url), "Invoicefdp.exe");
    assert_eq!(title("A\u{200B}B\u{2067}C\u{2069}\u{0007}", url), "ABC");
    assert_eq!(title("\u{202E}\u{200B}", url), "example.com", "nothing left: the site");
}

#[test]
fn the_bar_says_why_a_host_is_spelled_out_before_a_cut_page() {
    let wide = 2000;
    let (said, room) = notice(Some(Doubt::LookAlike), true, wide).expect("said");
    assert_eq!(said, words(Doubt::LookAlike));
    assert!(room <= wide / 2 && room > 0);
    assert_eq!(notice(None, true, wide), Some((TRUNCATED, notice_w())));
    assert_eq!(notice(None, false, wide), None);
}

#[test]
fn a_narrow_bar_says_why_in_fewer_words_and_never_takes_over_half() {
    for d in [Doubt::LookAlike, Doubt::Hidden] {
        let (said, room) = notice(Some(d), false, 240).expect("said");
        assert_eq!(said, short_words(d), "{d:?}");
        assert!(room <= 120, "{d:?}: {room}");
        let (_, tiny) = notice(Some(d), false, 40).expect("said");
        assert!(tiny <= 20, "{d:?}: {tiny}");
    }
}

#[test]
fn an_address_at_rest_drops_its_scheme_then_its_path_never_its_host() {
    let url = "https://xn--80ak6aa92e.com/sign-in";
    let room = |n: usize| move |s: &str| s.len() <= n;
    assert_eq!(rest_span(url, room(99)), (0, url.len()), "whole when it fits");
    assert_eq!(&url[rest_span(url, room(30)).0..], "xn--80ak6aa92e.com/sign-in");
    let (a, b) = rest_span(url, room(20));
    assert_eq!(&url[a..b], "xn--80ak6aa92e.com", "the host alone");
    let (a, b) = rest_span(url, room(4));
    assert_eq!(&url[a..b], "xn--80ak6aa92e.com", "the host is the last to go");
    assert_eq!(rest_span("about:blank", room(2)), (0, 11), "no host: as it is");
}
