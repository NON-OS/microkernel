// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! A browsing session leaves no place visited on the log: each line the
//! browser gives it for a load, however the load ended, and for a site
//! forgotten, has every host, address and web address put as "a site" or
//! "an address". The person's own pages (about:loads, the status line)
//! keep the names; the serial console never has them.

use super::fetch_fixtures::url_of;
use super::words_tests::{CODES, NYM, TOR};
use crate::browser::cookie::store::forgot_words;
use crate::browser::fetch::load_log::{log_copy, unnamed, SERVICES};
use crate::browser::fetch::nav_trace::{line, stopped};
use crate::browser::fetch::tls_reason::sentence;
use crate::browser::fetch::types::{Fetch, Phase, TlsWhy};
use crate::browser::fetch::words::words;
use crate::browser::mem_room::refused_line;
use crate::browser::net::mixnet::Way;
use crate::browser::tls13::CertProblem;

/// The places a session visits, and the names each must never leave.
const VISITS: [(&str, &[&str]); 5] = [
    ("https://shop.example/cart?id=7", &["shop.example", "cart", "id=7"]),
    ("https://www.news.example.org/today", &["news.example.org", "today"]),
    ("http://10.0.2.2:8080/", &["10.0.2.2"]),
    ("https://xn--bcher-kva.example/", &["xn--bcher-kva", "bcher"]),
    ("http://abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuvw.onion/", &["abcdefgh"]),
];

fn clean(copy: &str, names: &[&str]) {
    for name in names {
        assert!(!copy.contains(name), "{name} on the log: {copy}");
    }
    assert!(!copy.contains("://"), "a web address on the log: {copy}");
}

/// What a load of `url` gives the log, for each way it can end.
fn lines_of(url: &str) -> Vec<String> {
    let f = Fetch::new(url_of(url), 7, Phase::ReadBody, 1_000);
    let host = f.url.host.clone();
    let mut said: Vec<String> = vec![String::from("HTTP/1.1 200 OK")];
    for way in [Way::Direct, NYM, TOR] {
        said.extend(CODES.iter().map(|code| words(code, way, &host)));
    }
    let problems = [
        CertProblem::Expired,
        CertProblem::NotYetValid,
        CertProblem::NameMismatch,
        CertProblem::UnknownIssuer,
        CertProblem::Unreadable,
    ];
    let mut whys: Vec<TlsWhy> = problems.iter().map(|p| TlsWhy::Cert(Some(*p), 0)).collect();
    whys.extend([TlsWhy::Cert(None, 0), TlsWhy::SelfSigned, TlsWhy::Tls12Only, TlsWhy::Clock(0)]);
    said.extend(whys.into_iter().map(|why| sentence(why, &host)));
    let mut out: Vec<String> = said.iter().map(|s| line(&f, 9_000, &stopped(&f, s))).collect();
    out.push(line(&f, 9_000, &format!("moved to {url}")));
    out.push(format!(
        "[BROWSER] {host}: shown before its styles, 2 sheets still to come after 3 s\n"
    ));
    out.iter().map(|l| log_copy(l)).collect()
}

#[test]
fn a_browsing_session_logs_no_place_it_visited() {
    for (url, names) in VISITS {
        let lines = lines_of(url);
        assert!(lines.len() > 100, "{url}: every way a load ends");
        for copy in &lines {
            clean(copy, names);
            assert!(copy.starts_with("[BROWSER] "), "{copy}");
        }
        /* How it ended is kept: the stage, the time, the bytes, the way. */
        assert!(lines[0].contains("after 8 s, 0 B in, over "), "{}", lines[0]);
        for n in [0usize, 1, 3] {
            let site = url_of(url).host;
            clean(&unnamed(&forgot_words(&site, n)), names);
        }
    }
    for line in [refused_line("page", 3 << 20, 1 << 20), refused_line("image", 9 << 20, 0)] {
        assert_eq!(unnamed(&line), line, "sizes only");
    }
}

#[test]
fn a_word_that_names_a_place_is_put_in_words() {
    for (text, want) in [
        ("Forgot shop.example: 1 cookie removed", "Forgot a site: 1 cookie removed"),
        ("(see https://a.example/x?y=1).", "(see an address)."),
        ("from 192.168.1.20 and [fe80::1]:80", "from an address and [an address]:80"),
        ("for *.cdn.example.net only", "for *.a site only"),
        ("at bücher.example, or a.b.example:443/", "at a site, or an address/"),
        ("abc.onion refused", "a site refused"),
    ] {
        assert_eq!(unnamed(text), want, "{text}");
    }
}

#[test]
fn every_other_word_is_kept_as_it_was() {
    for text in [
        "[BROWSER] tls flight cut off bytes 4096",
        "HTTP/1.1 404 Not Found after 2 s, 1.0 MB in, over Tor",
        "at 12:30:45, e.g. NONOS 0.9.4, v1.2",
        "The network service net.sockets is not running; net.dns, net.socks5, net.anon too.",
        "[BROWSER-MEM] page refused: needs 3.0 MB, 1.0 MB free",
    ] {
        assert_eq!(unnamed(text), text);
    }
    assert_eq!(SERVICES.len(), 4);
}

/* Every line the browser writes to the log, and where it is given the
 * copy that names no place. */
#[test]
fn the_log_is_written_in_these_places_only() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_browser/src");
    let mut writers = Vec::new();
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().map(Result::unwrap) {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                let calls = text.matches("debug_line(").count() + text.matches("say(&Line").count();
                if calls > 0 && !text.contains("fn debug_line(") {
                    let rel = p.strip_prefix(root).unwrap().display().to_string();
                    writers.push((rel, calls));
                }
            }
        }
    }
    writers.sort();
    let want: Vec<(String, usize)> = [
        /* the forget: its words with the site put as "a site" */
        ("browser/event/forget_site.rs", 1),
        /* "script stopped: Time" or "Memory" */
        ("browser/event/script_stop.rs", 1),
        /* every load line, given as `log_copy` (load_log::note) */
        ("browser/fetch/net_wire.rs", 1),
        /* the late styles line, given as `log_copy` */
        ("browser/fetch/tick.rs", 1),
        /* the size of a refused image or page, and what was free */
        ("browser/image/decode.rs", 1),
        ("browser/mem_room.rs", 2),
        /* "history cleared", fixed words, and what Clear all took, by
         * counts alone (kept_now.rs `cleared_words`) */
        ("browser/settings/privacy.rs", 2),
    ]
    .iter()
    .map(|(f, n)| (String::from(*f), *n))
    .collect();
    assert_eq!(writers, want);
    let read = |f: &str| std::fs::read_to_string(format!("{root}/{f}")).unwrap();
    assert!(read("browser/event/forget_site.rs")
        .contains("say(&Line::new(b\"BROWSER\").text(load_log::unnamed(&line).as_bytes()));"));
    assert!(read("browser/fetch/tick.rs").contains("debug_line(super::load_log::log_copy(&line)"));
    let privacy = read("browser/settings/privacy.rs");
    assert!(privacy.contains("text(CLEARED.as_bytes())"));
    assert!(privacy.contains("let said = cleared_words(before);\n    let _ = say(&Line::new(b\"BROWSER\").text(said.as_bytes()));"));
    let sizes = read("browser/mem_room.rs");
    assert!(
        sizes.contains("debug_line(refused_line(\"page\", page_need(bytes), room).as_bytes());")
    );
    assert!(sizes.contains("debug_line(refused_line(\"page\", need, room).as_bytes());"));
}
