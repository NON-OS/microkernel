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

//! The Site data page, opened from Settings: each site that keeps anything,
//! by name, what it keeps in plain words and a button that forgets it, the
//! line under the title saying all of it is in memory only, against its
//! golden; and with nothing kept, words that say so. A press on a site's
//! button names that site's row. Its own binary, so the scale races no
//! other test. SETUP_GOLDEN=update refreshes the frame.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use capsule_browser_proofs::browser::pages::body::draw;
use capsule_browser_proofs::browser::shell::site_data::{SiteKeeps, NONE_KEPT};
use capsule_browser_proofs::browser::shell::{Page, Shell};
use capsule_browser_proofs::browser::ui::list_geom::ListGeom;
use capsule_browser_proofs::browser::ui::page_key::{key, live};
use capsule_browser_proofs::browser::ui::page_part::PagePart;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::widgets::Controls;

use golden::check;
use shot::Shot;

const W: u32 = 1280;
const H: u32 = 720;

fn keeps(site: &str, cookies: usize, visits: usize, connections: usize, loads: usize) -> SiteKeeps {
    let site = site.into();
    SiteKeeps { site, cookies, visits, pages: 0, connections, addresses: 0, loads }
}

fn page(sites: Vec<SiteKeeps>) -> (Shell, Vec<u32>, Controls<PagePart>) {
    let s = Shell { page: Page::Sites, sites, ..Shell::default() };
    let mut px = vec![0u32; (W * H) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H };
    let mut c = Controls::new();
    draw(&s, &ListGeom::new(W as i32, H as i32, 0), 0, &mut fb, &mut c);
    (s, px, c)
}

#[test]
fn each_site_says_what_it_keeps_and_can_be_forgotten() {
    set_scale(4);
    let mut news = keeps("news.example", 0, 3, 0, 4);
    news.pages = 2;
    news.addresses = 1;
    let (s, px, c) =
        page(vec![keeps("mail.example", 2, 1, 1, 2), news, keeps("shop.example", 5, 0, 0, 0)]);
    check("site_data_page", &Shot { w: W, h: H, px });
    /* Each row's button forgets that row's site, and only while it is
     * still the site the row was drawn for. */
    for (i, site) in ["mail.example", "news.example", "shop.example"].into_iter().enumerate() {
        let forget = PagePart::Remove(i, key(site, 0));
        assert!(live(&s, forget), "{site}");
        assert!(!live(&s, PagePart::Remove(i, key("other.example", 0))), "{site}");
    }
    let pressed: Vec<PagePart> = (0..H as i32)
        .flat_map(|y| (0..W as i32).map(move |x| (x, y)))
        .filter_map(|(x, y)| c.at(x, y))
        .filter(|p| matches!(p, PagePart::Remove(..)))
        .collect();
    for i in 0..3 {
        assert!(
            pressed.iter().any(|p| matches!(p, PagePart::Remove(j, _) if *j == i)),
            "row {i}'s button"
        );
    }
}

#[test]
fn with_nothing_kept_the_page_says_so() {
    set_scale(4);
    let (_, empty, _) = page(Vec::new());
    let (_, one, _) = page(vec![keeps("shop.example", 1, 0, 0, 0)]);
    assert_ne!(empty, one, "the empty page is not the list");
    assert!(NONE_KEPT.contains("keep no cookies"), "{NONE_KEPT}");
}

#[test]
fn a_look_alike_site_is_named_spelled_out() {
    set_scale(4);
    let (_, alike, _) = page(vec![keeps("аррӏе.com", 1, 0, 0, 0)]);
    let (_, spelled, _) = page(vec![keeps("xn--80ak6aa92e.com", 1, 0, 0, 0)]);
    assert_eq!(alike, spelled, "named as the address bar names it");
}
