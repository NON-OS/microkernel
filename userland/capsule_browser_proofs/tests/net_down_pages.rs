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

//! What a page says when the network is down or blocked, drawn at the
//! largest text size, as the tab shows it, against its golden: a name with
//! no address, no DNS server reachable, a DNS server that refused the
//! lookup, a site that would not accept a connection, no direct network,
//! Tor or the Nym mixnet not up, and no network at all.
//! Each page says what happened and what to do, in words that fit the
//! window whole. Its own binary, so the scale and the text size race no
//! other test. SETUP_GOLDEN=update refreshes the frames.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use capsule_browser_proofs::browser::doc_paint::paint_doc;
use capsule_browser_proofs::browser::fetch::proxy_fault::NOT_READY;
use capsule_browser_proofs::browser::fetch::render_error::render_error;
use capsule_browser_proofs::browser::fetch::words::words;
use capsule_browser_proofs::browser::layout::boxmodel::css_px;
use capsule_browser_proofs::browser::net::mixnet::{Network, Way, NO_NETWORK};
use nonos_app_skeleton::PaintBuffer;
use nonos_route_link::Proxy;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::font::ttf::text_scale;

use golden::check;
use shot::Shot;

const TOR: Way = Way::Proxy { net: Network::Tor, port: 42, proxy: Proxy::Tor };
const NYM: Way = Way::Proxy { net: Network::Nym, port: 41, proxy: Proxy::Nym };
const PAGE_BG: u32 = 0xFF18_1B20;

#[test]
fn each_page_reads_whole_at_the_largest_text_size() {
    set_scale(4);
    text_scale::set_steps(text_scale::step_count() - 1);
    let cases = [
        ("net_no_address", words("dns failed", Way::Direct, "shop.example"), "Check the spelling"),
        ("net_no_dns", words("dns unreachable", Way::Direct, "shop.example"), "Check the network"),
        ("net_dns_refused", words("dns refused", Way::Direct, "shop.example"), "Try again later"),
        (
            "net_connect_failed",
            words("connect failed", Way::Direct, "shop.example"),
            "Try again later",
        ),
        (
            "net_no_route_direct",
            words(Network::Direct.absent(), Way::Direct, "shop.example"),
            "restart this computer",
        ),
        ("net_tor_down", words(NOT_READY, TOR, "shop.example"), "Settings, Network"),
        ("net_no_network", words(NO_NETWORK, TOR, "shop.example"), "join Wi-Fi in Settings"),
        ("net_nym_down", words(NOT_READY, NYM, "shop.example"), "Settings, Network"),
    ];
    let (w, h) = (1280u32, 800u32);
    for (name, said, todo) in cases {
        assert!(said.contains(todo), "{name} says what to do: {said}");
        let doc = render_error(&said, css_px(w as i32) as u32);
        let mut px = vec![0u32; (w * h) as usize];
        let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
        paint_doc(Some(&doc), "", 0, &mut fb);
        let last = doc.lines.last().map(|l| l.y + l.height).unwrap_or(0);
        assert!(last > 0, "{name}: something is laid out");
        let ink = px.iter().filter(|&&p| p != PAGE_BG).count();
        assert!(ink > 4000, "{name}: the words are drawn, {ink} pixels");
        check(name, &Shot { w, h, px });
    }
    text_scale::set_steps(1);
}
