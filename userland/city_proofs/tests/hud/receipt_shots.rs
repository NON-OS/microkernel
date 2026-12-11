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
//! The receipt panel over the recorded city once a receipt event is folded
//! in: every link not checked and no seal while no checker has reported, a
//! seal only once every link passed, and a failed link drawn apart.

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::world::{Check, Checked};
use nonos_city::{render, City, Frame, Stats};
use nonos_eventlog::{Admission, Event, Receipt};

use super::city::hud::{self, Hud};
use super::png;
use super::shots::slider;

const ID: [u8; 32] = [0x5e; 32];

fn shot(city: &City, hud: &Hud) -> Vec<u32> {
    let mut px = vec![0u32; 1280 * 720];
    render(city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: 720 };
    let slider = slider(city, Playhead::Live);
    hud::paint(&mut fb, hud, &Stats::of(city), city, &slider, None, 0);
    px
}

#[test]
fn a_receipt_is_sealed_only_when_a_checker_passed_every_link() {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    let receipt = Receipt { id: ID, elf_digest: [0x0e; 32], admission: Admission::LocalBuild };
    city.apply_event(city.t_ms, &Event::Receipt(receipt));
    let mut hud = Hud::new();
    let closed = shot(&city, &hud);
    hud.receipt = Some(0);
    let unchecked = shot(&city, &hud);
    let all = Checked { links: core::array::from_fn(|_| Check::Passed), extra_axioms: 74 };
    hud.checks.insert(ID, all.clone());
    let sealed = shot(&city, &hud);
    let mut failed = all;
    failed.links[6] = Check::Failed("the quote's challenge is not link 6".into());
    hud.checks.insert(ID, failed);
    let one_failed = shot(&city, &hud);
    hud.receipt = Some(9);
    hud.checks.clear();
    assert_eq!(shot(&city, &hud), unchecked, "a pick past the last receipt shows the last");
    let shots = [&closed, &unchecked, &sealed, &one_failed];
    for (i, a) in shots.iter().enumerate() {
        for b in &shots[i + 1..] {
            assert_ne!(a, b);
        }
    }
    for (px, name) in [(&unchecked, "unchecked"), (&sealed, "sealed"), (&one_failed, "failed")] {
        png::save(&format!("city_hud_receipt_{name}_1280x720"), px, 1280);
    }
}

#[test]
fn a_city_with_no_receipt_says_so() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    assert!(city.receipts.is_empty());
    let mut hud = Hud::new();
    let closed = shot(&city, &hud);
    hud.receipt = Some(0);
    assert_ne!(shot(&city, &hud), closed);
}
