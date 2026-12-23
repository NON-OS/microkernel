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

//! The type is as large as the canvas allows, and the longest text of each
//! cell of a row ends before the next one.

use nonos_policy_proto::apps::OPTIONAL;
use nonos_policy_proto::wallpaper_labels::WALLPAPER_LABELS;
use setup_screen_proofs::displays::canvases;
use setup_screen_proofs::qwen::labels::LABELS;
use setup_screen_proofs::render::ink::{latin1, width, Style};
use setup_screen_proofs::render::layout::{layout, Layout};

fn each_layout(mut check: impl FnMut(&str, &Layout)) {
    for c in canvases() {
        check(&format!("{}x{}", c.width, c.height), &layout(c.width, c.height));
    }
}

#[test]
fn the_cells_of_a_row_do_not_run_into_each_other() {
    each_layout(|at, l| {
        let fits = |name: &str, style: Style, room: u32| {
            let w = width(l, name, style);
            assert!(w + l.px(12) <= room, "{at}: \"{name}\" is {w} wide, has {room}");
        };
        for app in OPTIONAL {
            fits(&latin1(app.name), Style::Strong, l.px(230));
            let off = width(l, "Off", Style::Body);
            fits(&latin1(app.purpose), Style::Body, l.col_w - l.px(230) - off);
        }
        for (_, name) in LABELS {
            fits(&latin1(name), Style::Strong, l.px(270));
        }
        let size = width(l, "123.4 GB", Style::Body);
        for note in ["needs 975 MB to run, on this stick", "needs 21.5 GB to run"] {
            fits(note, Style::Body, l.col_w - l.px(270) - size);
        }
        let desktop = width(l, "Desktop", Style::Body);
        for name in WALLPAPER_LABELS {
            fits(&latin1(name), Style::Strong, l.px(400) - desktop);
        }
        let ssid = "W".repeat(32);
        let secured = width(l, "Default, private", Style::Body);
        assert!(width(l, &ssid, Style::Strong) < l.col_w, "{at}: a network name");
        fits("Riverside-Library-Guest-Network5", Style::Strong, l.col_w - secured);
        for head in ["Installed software", "Qwen model"] {
            fits(head, Style::Body, l.px(250));
        }
    });
}

/// Read at arm's length: body text is 24 pixels at 1080p and grows with the
/// canvas, and no text is smaller than 14 anywhere.
#[test]
fn text_is_as_large_as_the_canvas_allows() {
    // The line box of Geist, which the rasteriser sizes by, over its em.
    let em = |px: f32| px / 1.3;
    let l = layout(1920, 1080);
    assert!(em(l.body_px) >= 24.0 && em(l.hint_px) >= 19.0, "{} {}", l.body_px, l.hint_px);
    let k = layout(3840, 2160);
    assert!(em(k.body_px) >= 48.0 && em(k.hint_px) >= 38.0);
    each_layout(|at, l| {
        assert!(em(l.body_px) >= 17.0 && em(l.hint_px) >= 14.0, "{at}");
    });
}
