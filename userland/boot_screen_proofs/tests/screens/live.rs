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

//! The ledger as the loader drives it: the clock calibrated, the screen
//! started, values noted and stages reported, each event redrawing only the
//! band of the mark and the lines, then the verified beat. The passed lines
//! show as cyan squares down the right edge of the column. The cost of a
//! band redraw against the whole screen is printed.

use boot_screen_proofs::display::boot::ledger::SIGNATURE;
use boot_screen_proofs::display::boot::ledger::{self, live, IMAGE, MEASURE, PROOF, ROLLBACK};
use boot_screen_proofs::display::boot::stage::StageStatus;
use boot_screen_proofs::display::constants::{STAGE_BLAKE3_HASH, STAGE_ED25519_VERIFY};
use boot_screen_proofs::display::constants::{STAGE_ELF_PARSE, STAGE_ZK_VERIFY};
use boot_screen_proofs::display::text::Text;
use boot_screen_proofs::screen::{shoot, Shot};

use crate::png::save;

/// Rows down the right edge of the 1080p column that hold a cyan square.
fn squares(s: &Shot) -> usize {
    let x = (s.w + 640) / 2 - 5;
    let cyan = |p: u32| (p >> 16 & 0xFF) < 150 && (p >> 8 & 0xFF) > 200 && (p & 0xFF) > 200;
    let lit: Vec<bool> = (0..s.h).map(|y| cyan(s.px[(y * s.w + x) as usize])).collect();
    lit.windows(2).filter(|w| w[1] && !w[0]).count()
}

fn start_checks() {
    live::start();
    live::stage(STAGE_BLAKE3_HASH, StageStatus::Running);
    live::note(MEASURE, Text::new().hex(&[0x6f, 0x1c, 0x3a, 0x9e, 0x52, 0xd7, 0x08, 0xb4, 0xe1]));
    live::stage(STAGE_BLAKE3_HASH, StageStatus::Success);
    live::note(SIGNATURE, Text::new().push(b"ed25519 + ml-dsa-65"));
    live::stage(STAGE_ED25519_VERIFY, StageStatus::Running);
    live::stage(STAGE_ED25519_VERIFY, StageStatus::Success);
    live::event(ROLLBACK, StageStatus::Running);
}

#[test]
fn the_loader_drives_the_ledger_line_by_line() {
    let (w, h) = (1920, 1080);
    let running = shoot(w, h, 0, || {
        ledger::calibrate(|us| std::thread::sleep(std::time::Duration::from_micros(us as u64)));
        start_checks();
    });
    save("ledger_live_running", &running);
    assert_eq!(squares(&running), 2, "two checks passed");
    let done = shoot(w, h, 0, || {
        start_checks();
        live::redraw();
        assert!(ledger::verified(|_| panic!("unfinished checks entered the verified animation")));
        live::note(ROLLBACK, Text::new().push(b"14 \xB3 14"));
        live::event(ROLLBACK, StageStatus::Success);
        live::note(PROOF, Text::new().hex(&[0x9e, 0x0d, 0x44, 0xb1, 0x7a, 0xc3, 0xf2, 0x08, 0x5d]));
        live::stage(STAGE_ZK_VERIFY, StageStatus::Running);
        live::stage(STAGE_ZK_VERIFY, StageStatus::Success);
        live::note(IMAGE, Text::new().size(23_400_000));
        live::stage(STAGE_ELF_PARSE, StageStatus::Running);
        live::stage(STAGE_ELF_PARSE, StageStatus::Success);
        let frames = std::cell::Cell::new(0);
        assert!(ledger::verified(|us| {
            assert!(live::on());
            frames.set(frames.get() + us);
        }));
        assert_eq!(frames.get(), 600_000);
        assert!(ledger::verified(|_| panic!("completion animation repeated")));
    });
    save("ledger_live_verified", &done);
}

#[test]
fn an_unchecked_or_refused_line_cannot_finish_the_ledger() {
    shoot(1920, 1080, 0, || {
        for status in [StageStatus::Unchecked, StageStatus::Failed] {
            live::start();
            for line in [MEASURE, SIGNATURE, ROLLBACK, PROOF, IMAGE] {
                let observed = if line == ROLLBACK { status } else { StageStatus::Success };
                live::event(line, observed);
            }
            live::event(ROLLBACK, StageStatus::Running);
            live::event(ROLLBACK, StageStatus::Success);
            assert!(ledger::verified(|_| panic!("incomplete verification")));
        }
        live::start();
        assert!(ledger::verified(|_| panic!("a new boot retained the previous checks")));
    });
}
