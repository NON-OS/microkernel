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

//! Each refused certificate the reader is most likely to meet (expired, a
//! wrong name, self-signed, an unknown authority) drawn as the page the tab
//! shows, against its golden. Its own binary, so the scale races no other
//! test. A page refused because this machine's clock is not set says so,
//! and what to do, against its golden too. SETUP_GOLDEN=update refreshes
//! the frames.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use capsule_browser_proofs::browser::doc_paint::paint_doc;
use capsule_browser_proofs::browser::fetch::cert_page::cert_page;
use capsule_browser_proofs::browser::fetch::render_error::{render_error, render_page};
use capsule_browser_proofs::browser::fetch::tls_reason::sentence;
use capsule_browser_proofs::browser::fetch::types::TlsWhy;
use capsule_browser_proofs::browser::tls13::CertProblem;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::set_scale;

use golden::check;
use shot::Shot;

const AT: u64 = 20261003091500;
const PAGE_BG: u32 = 0xFF18_1B20;

#[test]
fn each_certificate_page_matches_its_golden() {
    set_scale(4);
    let cases = [
        ("cert_expired", TlsWhy::Cert(Some(CertProblem::Expired), AT)),
        ("cert_wrong_name", TlsWhy::Cert(Some(CertProblem::NameMismatch), AT)),
        ("cert_self_signed", TlsWhy::SelfSigned),
        ("cert_unknown_issuer", TlsWhy::Cert(Some(CertProblem::UnknownIssuer), AT)),
    ];
    let (w, h) = (800u32, 360u32);
    for (name, why) in cases {
        let page = cert_page(why, "shop.example").expect("a certificate page");
        let doc = render_page(&page.heading, &page.paragraphs, w);
        let bottom = doc.lines.last().map(|l| l.y + l.height).unwrap_or(0);
        assert!(bottom <= h, "{name}: the page fits the frame, {bottom} > {h}");
        let mut px = vec![0u32; (w * h) as usize];
        let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
        paint_doc(Some(&doc), "", 0, &mut fb);
        let ink = px.iter().filter(|&&p| p != PAGE_BG).count();
        assert!(ink > 2000, "{name}: the words are drawn, {ink} pixels");
        check(name, &Shot { w, h, px });
    }
}

#[test]
fn the_clock_not_set_page_says_what_to_do() {
    set_scale(4);
    let said = sentence(TlsWhy::Clock(0), "shop.example");
    assert!(
        said.contains("clock is not set") && said.contains("Set the date and time in Settings"),
        "{said}"
    );
    assert!(
        cert_page(TlsWhy::Clock(0), "shop.example").is_none(),
        "it is refused, not a certificate page"
    );
    let (w, h) = (800u32, 360u32);
    let doc = render_error(&said, w);
    let bottom = doc.lines.last().map(|l| l.y + l.height).unwrap_or(0);
    assert!(bottom <= h, "the page fits the frame, {bottom} > {h}");
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    paint_doc(Some(&doc), "", 0, &mut fb);
    check("cert_clock_not_set", &Shot { w, h, px });
}
