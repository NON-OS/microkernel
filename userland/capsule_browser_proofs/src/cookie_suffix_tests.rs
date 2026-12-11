// NONOS Operating System (AGPL-3.0-or-later)
//! The public suffix rule for the Domain of a cookie (NKA-2026-096): a site can
//! set a cookie for its registrable domain, never for a suffix above it,
//! from a header or from a script; the list wildcard and exception rules
//! and its default rule hold; and the shipped list names the suffixes.

use crate::browser::cookie::jar::Jar;
use crate::browser::cookie::parse::{parse, Origin};
use crate::browser::cookie::suffix::{is_public_suffix, suffix_in};

/* 2026-10-03T12:00:00Z. */
const NOW: i64 = 1_791_028_800;
const STORE: &str = include_str!("../../capsule_browser/src/browser/cookie/store.rs");

fn https(host: &str) -> Origin<'_> {
    Origin { host, path: "/", secure: true }
}

fn planted(line: &str, from: &str, to: &str) -> bool {
    let mut jar = Jar::new();
    for from_script in [false, true] {
        if let Some(c) = parse(line, &https(from), NOW, from_script) {
            jar.set(c, true, from_script, NOW);
        }
    }
    jar.header(to, "/", true, false, NOW).contains("sid=")
}

#[test]
fn a_site_under_a_suffix_cannot_plant_a_cookie_for_the_suffix() {
    for (from, domain, to) in [
        ("a.co.uk", "co.uk", "b.co.uk"),
        ("a.co.uk", ".CO.UK", "b.co.uk"),
        ("evil.github.io", "github.io", "victim.github.io"),
        ("www.example.com", "com", "other.com"),
        ("x.bar.ck", "bar.ck", "y.bar.ck"),
    ] {
        assert!(parse(&format!("sid=1; Domain={domain}"), &https(from), NOW, false).is_none(), "{domain}");
        assert!(!planted(&format!("sid=1; Domain={domain}"), from, to), "{from} -> {to}");
    }
}

#[test]
fn a_registrable_domain_is_still_a_domain_cookie() {
    let c = parse("sid=1; Domain=example.co.uk", &https("www.example.co.uk"), NOW, false).expect("a cookie");
    assert_eq!((c.domain.as_str(), c.host_only), ("example.co.uk", false));
    assert!(planted("sid=1; Domain=example.co.uk", "www.example.co.uk", "shop.example.co.uk"));
    assert!(planted("sid=1; Domain=www.ck", "a.www.ck", "b.www.ck"), "an exception rule is registrable");
}

#[test]
fn a_suffix_that_is_the_host_itself_gives_a_host_only_cookie() {
    let c = parse("sid=1; Domain=github.io", &https("github.io"), NOW, false).expect("a cookie");
    assert_eq!((c.domain.as_str(), c.host_only), ("github.io", true));
    assert!(!planted("sid=1; Domain=github.io", "github.io", "a.github.io"));
}

#[test]
fn the_list_algorithm_over_every_domain_of_a_small_list() {
    let rules = "com\nco.uk\n*.ck\n!www.ck\n";
    let cases = [
        ("com", true), ("co.uk", true), ("uk", true), ("ck", true), ("foo", true),
        ("bar.ck", true), ("www.ck", false), ("a.www.ck", false), ("a.bar.ck", false),
        ("example.com", false), ("example.co.uk", false), ("a.example.co.uk", false),
    ];
    for (domain, suffix) in cases {
        assert_eq!(suffix_in(rules, domain), suffix, "{domain}");
    }
}

#[test]
fn the_shipped_list_names_the_suffixes() {
    for d in ["com", "co.uk", "github.io", "xn--55qx5d.cn", "bar.ck", "zz"] {
        assert!(is_public_suffix(d), "{d}");
    }
    for d in ["example.com", "example.co.uk", "www.ck", "user.github.io"] {
        assert!(!is_public_suffix(d), "{d}");
    }
}

#[test]
fn headers_and_scripts_both_reach_the_rule() {
    assert!(STORE.contains("parse(line, &at, now, false)"));
    assert!(STORE.contains("parse(line, &at, now, true)"));
}
