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

//! DMA protection: one value for the screen, the hand-off flag, the log and
//! PCR 12, kept in the sealed record, and what it holds when it is not kept.

use super::{defaults, laptop, model};
use crate::setup::machine::{Entry, Machine};
use crate::setup::table::DMA;
use crate::tui::setup::Source;

const CHOOSE: &str = include_str!("../../../src/setup/choose.rs");
const EARLY: &str = include_str!("../../../src/setup/early.rs");
const MEASURE: &str = include_str!("../../../src/setup/measure.rs");
const GATHER: &str = include_str!("../../../src/handoff/exit/gather.rs");
const PIPELINE: &str = include_str!("../../../src/entry/pipeline.rs");

fn body<'a>(text: &'a str, start: &str) -> &'a str {
    let at = text.find(start).unwrap_or_else(|| panic!("{start}"));
    &text[at..at + text[at..].find("\n}\n").expect("its end")]
}

/// "On" on the screen means on everywhere: what is locked or changed on it
/// is what the flag and the measurement carry.
#[test]
fn the_screen_the_flag_and_the_measurement_carry_one_value() {
    assert!(body(CHOOSE, "pub fn choose(").contains("dma: values[DMA] == 1"));
    assert!(body(CHOOSE, "pub fn choose(").contains("let values = model.effective();"));
    assert!(PIPELINE.contains("install.dma_consent = chosen.dma;"));
    assert!(GATHER.contains("if install.dma_consent {"));
    assert!(GATHER.contains("            install.dma_consent,\n"));
    assert!(MEASURE.contains("= chosen.dma as u8;"));
    for source in [GATHER, MEASURE] {
        assert!(!source.contains("dma_consent("), "no value of its own");
    }
}

#[test]
fn a_consent_kept_before_does_not_outlive_a_stricter_boot() {
    let mut v = defaults();
    v[DMA] = 1;
    let m = Machine { iommu: false, ..laptop() };
    assert_eq!(m.effective(&v)[DMA], 1);
    for strict in [
        Machine { entry: Entry::AirGapped, ..m },
        Machine { entry: Entry::Hardened, ..m },
        Machine { hardened_build: true, ..m },
        Machine { raised: true, ..m },
    ] {
        assert_eq!(strict.effective(&v)[DMA], 0, "{strict:?}");
    }
}

/// The kernel honours the consent also beside an IOMMU it cannot use, so
/// the line says that and never "On" while the consent stands.
#[test]
fn beside_an_iommu_the_line_says_when_the_consent_counts() {
    let mut m = model(laptop());
    let (s, r) = super::model::place(DMA);
    assert_eq!(m.row(s, r).value, b"On");
    assert!(m.step(s, r, true));
    assert_eq!(m.row(s, r).value, b"Off if the IOMMU cannot be used");
    assert_eq!(m.effective()[DMA], 1);
    let mut bare = model(Machine { iommu: false, ..laptop() });
    assert!(bare.step(s, r, true));
    assert_ne!(bare.row(s, r).value, m.row(s, r).value);
}

#[test]
fn the_menu_switch_holds_for_this_start_and_never_replaces_refused_settings() {
    let switch = body(EARLY, "pub fn switch_dma(");
    let holds = switch.find("DMA.store(on, Ordering::Relaxed);").expect("this start");
    assert!(holds < switch.find("store::save(").expect("then the record"));
    assert!(switch.contains("Loaded::Refused { .. } => return !on,"));
    assert!(switch.contains("Err(_) => return false,"));
    let menu = include_str!("../../../src/bootmenu/run.rs");
    assert!(menu.contains("f.unkept = !setup::switch_dma(st, !setup::dma_consent());"));
    assert!(menu.contains("f.setup.dma_consent = setup::dma_consent();"));
}

/// The variable of an earlier loader is read once, only where no record
/// stands and none is missing, and goes.
#[test]
fn an_older_consent_moves_over_once() {
    let moved = body(EARLY, "fn move_old_consent(");
    assert!(moved.contains("if on && *loaded == Loaded::None && !switch_dma(st, true) {"));
    assert!(moved.trim_end().ends_with("drop_old_consent(rt);"));
    assert_eq!(EARLY.matches("old_consent(rt)").count(), 2);
}
