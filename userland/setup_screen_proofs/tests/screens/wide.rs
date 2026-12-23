// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Text nobody chose a length for: the name of a network, which others
//! give, in the widest letter there is.

use nonos_brand::screen::wrap::cut;
use nonos_wifi_client::{SavedError, ScanNetwork};
use setup_screen_proofs::displays::canvases;
use setup_screen_proofs::keep::INSTALL;
use setup_screen_proofs::render::ink::{width, Style};
use setup_screen_proofs::render::layout::layout;
use setup_screen_proofs::render::theme::BACKDROP;
use setup_screen_proofs::server::order::NETWORK;

use crate::filled::heard;
use crate::shot::Shot;
use crate::steps::frame;

/// The network step with `ssid` heard first: in the list, or asked its
/// passphrase.
fn step(ssid: &str, typing: bool, (w, h): (u32, u32)) -> Shot {
    frame(NETWORK, w, h, |c| {
        heard(c);
        c.net.nets[0] = ScanNetwork::new(ssid.as_bytes(), 60, true);
        (c.net.sel, c.net.typing) = (1, typing);
    })
}

#[test]
fn a_network_name_is_cut_before_what_stands_beside_it() {
    let widest = "W".repeat(32);
    for c in canvases() {
        let (w, h) = (c.width, c.height);
        let l = layout(w, h);
        let columns = |shot: &Shot, xs: std::ops::Range<u32>| -> Vec<u32> {
            let row = |y: u32| shot.px[(y * w) as usize..][..w as usize].to_vec();
            (0..l.keys_y)
                .flat_map(|y| row(y)[xs.start as usize..xs.end as usize].to_vec())
                .collect()
        };
        let from = l.col_x + l.col_w - width(&l, "Secured", Style::Body) - l.px(8);
        let [wide, short] = [&widest[..], "A"].map(|s| columns(&step(s, false, (w, h)), from..w));
        assert!(wide == short, "{w}x{h}: the name runs into its row");
        let asked = step(&widest, true, (w, h));
        let past = columns(&asked, l.col_x + l.col_w + l.reach..w);
        assert!(past.iter().all(|&p| p == BACKDROP), "{w}x{h}: the line leaves the column");
    }
}

#[test]
fn what_is_cut_ends_in_an_ellipsis_and_what_fits_is_whole() {
    let chars = |s: &str| s.chars().count() as u32;
    assert_eq!(cut("network", 7, chars), "network");
    assert_eq!(cut("network", 6, chars), "netwo\u{2026}");
    assert_eq!(cut("caf\u{E9}s", 4, chars), "caf\u{2026}");
    assert!(cut("network", 0, chars).chars().count() <= 1);
}

/// The error for a boot with no store says NONOS in the log, where text is
/// ASCII, and NØNOS on the screen.
#[test]
fn a_missing_store_is_named_as_the_logo_names_it() {
    let said = |why| {
        frame(NETWORK, 1280, 720, |c| {
            heard(c);
            (c.mode_confirmed, c.net.cannot_keep) = (INSTALL, Some(why));
        })
    };
    let plain = SavedError::Vfs(SavedError::NoStore.text());
    assert!(said(SavedError::NoStore).px != said(plain).px);
}
