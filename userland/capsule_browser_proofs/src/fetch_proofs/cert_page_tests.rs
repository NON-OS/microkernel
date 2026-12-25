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

//! A refused certificate is shown as a page in plain words, one for each
//! reason, and none of them offers a way on to the site. A secure
//! connection whose server sent what is no handshake or record is shown
//! as one whose security can't be checked, in the words of its failure.

use super::fetch_fixtures::awaiting_flight;
use super::fetch_wire::FakeWire;
use crate::browser::fetch::cert_page::{cert_page, security_page, NO_WAY_ON, SECURITY_UNCHECKED};
use crate::browser::fetch::constants::MAX_TLS_FLIGHT;
use crate::browser::fetch::run::run;
use crate::browser::fetch::types::Phase;
use crate::browser::fetch::types::TlsWhy;
use crate::browser::fetch::words::words;
use crate::browser::net::mixnet::Way;
use crate::browser::tls13::CertProblem;

const AT: u64 = 20261003091500;

fn page(why: TlsWhy) -> (String, Vec<String>) {
    let p = cert_page(why, "shop.example").expect("a certificate page");
    (p.heading, p.paragraphs)
}

fn cert(p: CertProblem) -> TlsWhy {
    TlsWhy::Cert(Some(p), AT)
}

#[test]
fn each_refusal_has_its_own_heading() {
    let cases = [
        (cert(CertProblem::Expired), "This site's certificate has expired"),
        (cert(CertProblem::NotYetValid), "This site's certificate is not valid yet"),
        (cert(CertProblem::NameMismatch), "This certificate is for a different site"),
        (TlsWhy::SelfSigned, "This site vouches for itself"),
        (
            cert(CertProblem::UnknownIssuer),
            "This site's certificate comes from an unknown authority",
        ),
        (cert(CertProblem::Unreadable), "This site's certificate could not be read"),
        (TlsWhy::Cert(None, AT), "This site's certificate did not check out"),
    ];
    for (why, heading) in cases {
        let (h, paras) = page(why);
        assert_eq!(h, heading);
        assert_eq!(paras.len(), 2, "{h}");
        assert!(paras[0].contains("shop.example"), "{h}: the site is named");
        assert_eq!(paras[1], NO_WAY_ON, "{h}: the way on is refused last");
    }
}

#[test]
fn a_dated_refusal_says_what_the_clock_reads() {
    for why in [cert(CertProblem::Expired), cert(CertProblem::NotYetValid)] {
        assert!(page(why).1[0].contains("2026-10-03 09:15 UTC"));
    }
    assert!(page(TlsWhy::Cert(Some(CertProblem::Expired), 0)).1[0]
        .contains("the clock could not be read"));
}

#[test]
fn no_page_offers_to_go_on() {
    for why in [
        cert(CertProblem::Expired),
        cert(CertProblem::NameMismatch),
        TlsWhy::SelfSigned,
        cert(CertProblem::UnknownIssuer),
    ] {
        let (h, paras) = page(why);
        let all = [h, paras.concat()].concat().to_lowercase();
        for offer in ["continue", "proceed", "anyway", "accept the risk", "exception"] {
            assert!(!all.contains(offer), "{offer:?} in {all}");
        }
        assert!(!all.contains('\u{2014}'));
    }
}

#[test]
fn a_refusal_that_is_not_the_certificate_keeps_its_page() {
    assert!(cert_page(TlsWhy::Clock(0), "a.example").is_none());
    assert!(cert_page(TlsWhy::Tls12Only, "a.example").is_none());
}

/* The page is set once the fetch has failed, and only when no retry is
 * waiting to replace it: the tab's state is not mounted here. */
#[test]
fn a_failed_fetch_shows_the_page_unless_it_is_retried() {
    let src = include_str!("../../../capsule_browser/src/browser/fetch/nav/commit_nav.rs");
    let fail = src.find("fail::fail(").expect("the fetch fails");
    let set = src.find("cert_page(why, &job.url.host)").expect("the page is made");
    assert!(fail < set, "the page comes after the failure");
    assert!(src[set..].contains("filter(|_| state.pending_nav.is_none())"));
    assert!(src[set..].contains("render_page(&page.heading, &page.paragraphs, width)"));
}

/* What a server sends on a secure connection that is no handshake: a
 * record of a type no hello is, a flight cut by the close, one that runs
 * past the cap. Each stops the fetch with a code whose page says the
 * site's security can't be checked, in that code's words. */
#[test]
fn a_flight_that_is_no_handshake_is_shown_as_unchecked_security() {
    let mut huge = vec![0x16, 0x03, 0x03, 0xff, 0xff];
    huge.resize(MAX_TLS_FLIGHT + 1024, 0x41);
    let cases: [(&str, Vec<u8>, bool); 3] = [
        ("a record that is no hello", b"\x16\x03\x03\x00\x04\x02\x00\x00\x00".to_vec(), false),
        ("a flight cut by the close", b"\x16\x03\x03\x00\x40\x02".to_vec(), true),
        ("a flight past the cap", huge, false),
    ];
    for (name, bytes, close) in cases {
        let mut w = FakeWire::at(0);
        let cf = crate::browser::tls13::client_flight(b"shop.example").expect("a hello");
        let mut f = awaiting_flight("https://shop.example/", 11, 0, cf);
        w.deliver(11, &bytes);
        if close {
            w.finished.push(11);
        }
        for _ in 0..64 {
            let until = w.now.get() + 30;
            run(&mut w, &mut f, until);
            if f.phase == Phase::Error {
                break;
            }
        }
        assert_eq!(f.phase, Phase::Error, "{name}");
        let code = f.error.expect("a code");
        let said = words(code, Way::Direct, "shop.example");
        let page =
            security_page(code, &said).unwrap_or_else(|| panic!("{name}: {code} has no page"));
        assert_eq!(page.heading, SECURITY_UNCHECKED, "{name}");
        assert_eq!(page.paragraphs, std::slice::from_ref(&said), "{name}");
        assert!(said.contains("shop.example") && said.ends_with('.'), "{name}: {said}");
    }
}

#[test]
fn only_a_connection_that_could_not_be_read_has_that_page() {
    for code in ["tls handshake failed", "tls record failed", "tls flight too large"] {
        assert!(security_page(code, "x").is_some(), "{code}");
    }
    for code in ["tls handshake refused", "tls too slow", "tls init failed", "timed out"] {
        assert!(security_page(code, "x").is_none(), "{code}");
    }
}

#[test]
fn a_certificate_page_comes_before_the_unchecked_one() {
    let src = include_str!("../../../capsule_browser/src/browser/fetch/nav/commit_nav.rs");
    let cert = src.find("cert_page(why, &job.url.host)").expect("the certificate page");
    let unchecked = src.find("or_else(|| security_page(code, &said))").expect("the other");
    assert!(cert < unchecked);
}
