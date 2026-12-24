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
//! reason, and none of them offers a way on to the site.

use crate::browser::fetch::cert_page::{cert_page, NO_WAY_ON};
use crate::browser::fetch::types::TlsWhy;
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
