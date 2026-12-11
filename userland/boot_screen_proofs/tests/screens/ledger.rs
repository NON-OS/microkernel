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

//! The ledger screen at every beat, for the storyboard: each check passing
//! in turn, the verified collapse with its one light, a refusal, and the
//! quiet path. The values are sample values of the shape the loader fills.

use boot_screen_proofs::display::boot::ledger::{draw_ledger, Ledger, Line, Outcome, Status};
use boot_screen_proofs::display::text::Text;
use boot_screen_proofs::screen::shoot;

use crate::golden::check;
use crate::ink::{ground, inked};
use crate::png::save;

fn line(label: &'static [u8], value: &[u8], ms: u32) -> Line {
    Line { label, value: Text::new().push(value), ms, status: Status::Pending, age_ms: 10_000 }
}

pub fn ledger(passed: usize, w: u32, h: u32) -> Ledger {
    let mut lines = [
        line(b"SIGNATURE", b"3F9A1C07D2E21B55A0C4", 12),
        line(b"MEASURE", b"6F1C3A9E52D708B4E1F09C2D", 31),
        line(b"ROLLBACK", b"14 \xB3 14", 2),
        line(b"PROOF", b"9E0D44B17AC3F2085D61", 412),
        line(b"CAPSULES", b"6 of 6 sealed", 6),
    ];
    for l in lines.iter_mut().take(passed) {
        l.status = Status::Passed;
    }
    let t = Text::new()
        .push(b"N\xD8NOS 0.9.4 \xB7 1dfa78c \xB7 GOP ")
        .dec(w as u64)
        .push(b"\x02")
        .dec(h as u64);
    Ledger {
        lines,
        outcome: Outcome::Running,
        elapsed_ms: 463,
        compact: false,
        telemetry: t.push(b" \xB7 463 ms"),
        remedy: b"Write the boot media again from a release you trust. Loader and kernel must come from the same release.",
        code: b"NB-SIG-02",
        sweep: None,
    }
}

#[test]
fn every_beat_of_the_storyboard_draws() {
    for (w, h) in [(1024, 768), (1920, 1080), (3840, 2160)] {
        let mut beats: Vec<(String, Ledger)> =
            (0..=5).map(|n| (format!("ledger_{n}_passed"), ledger(n, w, h))).collect();
        let mut done = ledger(5, w, h);
        done.outcome = Outcome::Verified;
        done.sweep = Some(500);
        beats.push(("ledger_6_verified".into(), done));
        let mut refused = ledger(0, w, h);
        refused.lines[0].status = Status::Refused;
        refused.outcome = Outcome::Refused(0);
        beats.push(("ledger_7_refused".into(), refused));
        let mut arriving = ledger(3, w, h);
        arriving.lines[2].age_ms = 60;
        beats.push(("ledger_3_arriving".into(), arriving));
        let mut quiet = ledger(2, w, h);
        quiet.compact = true;
        beats.push(("ledger_8_quiet".into(), quiet));
        for (name, l) in beats {
            let shot = shoot(w, h, 0, || draw_ledger(&l));
            save(&name, &shot);
            /* The beats the site and the films hold as stills. */
            let still = ["ledger_3_passed", "ledger_6_verified", "ledger_7_refused"];
            let hero = w == 3840 && name == "ledger_6_verified";
            if (w == 1920 && still.contains(&name.as_str())) || hero {
                check(&name, &shot);
            }
            assert!(inked(&shot, &ground(w, h)).is_some(), "{name} draws");
        }
    }
}
