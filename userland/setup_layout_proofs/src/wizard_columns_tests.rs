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

//! Setup row columns at the supported canvas sizes.

use nonos_policy_proto::apps::{OPTIONAL, REQUIRED};
use nonos_policy_proto::keyboard_layout_labels::KEYBOARD_LAYOUT_LABELS;

use crate::displays::canvases;
use crate::qwen_labels::LABELS;
use crate::wizard_layout::{column, layout, Layout, APPS_PURPOSE_AT, QWEN_CELLS, REVIEW_VALUE_AT};
use crate::{measure, Face};

fn body(l: &Layout, s: &str) -> u32 {
    measure(s, Face::Body, l.body_px, 0.0)
}

fn every_canvas(mut check: impl FnMut(&str, &Layout, u32)) {
    for c in canvases() {
        let l = layout(c.width, c.height);
        let (_, col_w) = column(c.width, l.unit);
        check(&format!("{}x{}", c.width, c.height), &l, col_w);
    }
}

#[test]
fn columns_inside_rows_do_not_run_into_each_other() {
    every_canvas(|at, l, col_w| {
        let u = l.unit;
        for app in OPTIONAL {
            let name = format!("off  {}", String::from_utf8_lossy(app.name));
            let end = 2 * u + body(l, &name);
            assert!(end + u <= APPS_PURPOSE_AT * u, "{at}: {name} runs into its purpose");
            let purpose = String::from_utf8_lossy(app.purpose);
            let end = APPS_PURPOSE_AT * u + body(l, &purpose);
            assert!(end + u <= l.list_w, "{at}: {purpose} runs out of its row");
        }
        for line in REQUIRED {
            let w = 2 * u + body(l, &String::from_utf8_lossy(line));
            assert!(w <= col_w, "{at}: a required line");
        }
        for head in [
            "1 Keyboard",
            "2 Name",
            "3 Computer",
            "4 Time zone",
            "5 Network",
            "6 Wallpaper",
            "7 Qwen model",
        ] {
            assert!(body(l, head) + u <= REVIEW_VALUE_AT * u, "{at}: {head} runs into its answer");
        }
        for name in KEYBOARD_LAYOUT_LABELS {
            let w = body(l, &String::from_utf8_lossy(name));
            assert!(w + 2 * u <= REVIEW_VALUE_AT * u + l.list_w, "{at}");
        }
        for (_, name) in LABELS {
            let name = String::from_utf8_lossy(name);
            let end = QWEN_CELLS[0] * u + body(l, &name);
            assert!(end + u <= QWEN_CELLS[1] * u, "{at}: {name} runs into its size");
        }
        let size = QWEN_CELLS[1] * u + body(l, "123.4 GB");
        assert!(size + u <= QWEN_CELLS[2] * u, "{at}: a size runs into its fit");
        for fit in ["needs 1.0 GB, on this stick", "needs 21.5 GB"] {
            let end = QWEN_CELLS[2] * u + body(l, fit);
            assert!(end <= l.list_w, "{at}: {fit} runs out of its row");
        }
    });
}
