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

//! The plugged-in stick in the Files sidebar: a card stacked on the drive
//! card while the drive service sends one, clicked to eject only while the
//! service offers Eject, gone with the stick, and withheld like the drive
//! card in a window too short for it. A service that stops answering is
//! let be for a doubling run of ticks. Its own binary: the scale is set.

use files_screen_proofs::fm::event_side::{on_side, shown_rows};
use files_screen_proofs::fm::paint_sidebar::paint_sidebar;
use files_screen_proofs::fm::sidebar_model::{SideHit, SideKind};
use files_screen_proofs::fm::state::State;
use files_screen_proofs::fm::stick_poll::StickCard;
use nonos_app_skeleton::{EventOutcome, PaintBuffer};
use nonos_drives::wire::{Card, Kind};
use nonos_drives::words::NOT_OPENABLE;
use nonos_toolkit::design::scale::set_scale;

fn drive(can_eject: bool, note: &str) -> Card {
    Card {
        kind: Kind::Drive,
        can_eject,
        title: "Holiday".into(),
        detail: "16 GB · FAT32".into(),
        note: note.into(),
    }
}

fn state(h: u32, card: Option<Card>) -> State {
    let mut s = State::new();
    s.win_w = 1200;
    s.win_h = h;
    s.stick.answered(card);
    s
}

fn stick_row(s: &State) -> Option<(usize, u32, u32, bool)> {
    let rows = shown_rows(s);
    let i = rows.iter().position(|r| r.kind == SideKind::Stick)?;
    let r = &rows[i];
    Some((i, r.y, r.h, matches!(r.hit, Some(SideHit::Eject))))
}

#[test]
fn with_no_stick_the_rail_is_as_it_was() {
    set_scale(4);
    let s = state(900, None);
    assert!(stick_row(&s).is_none());
    let none = state(900, Some(Card { kind: Kind::None, ..drive(false, "") }));
    assert!(none.stick.card.is_none(), "a card of no stick is kept as none");
}

#[test]
fn a_stick_sits_on_the_drive_card_and_ejects_when_clicked() {
    set_scale(4);
    let s = state(900, Some(drive(true, "")));
    let (_, y, h, ejects) = stick_row(&s).expect("a stick card");
    assert!(ejects);
    let rows = shown_rows(&s);
    let store = rows.iter().find(|r| r.kind == SideKind::Storage).expect("the drive card");
    assert!(y + h <= store.y, "the stick card is above the drive card");
}

#[test]
fn a_card_that_cannot_be_opened_or_is_safe_offers_no_click() {
    set_scale(4);
    let mut s = state(
        900,
        Some(Card {
            kind: Kind::NotOpenable,
            can_eject: false,
            title: "USB drive".into(),
            detail: String::new(),
            note: NOT_OPENABLE.into(),
        }),
    );
    let (i, _, _, ejects) = stick_row(&s).expect("the card still says why");
    assert!(!ejects);
    assert!(on_side(&mut s, i) == EventOutcome::Idle);
    assert!(s.stick.card.is_some(), "and the click does nothing");
    let mut s = state(900, Some(drive(false, "Safe to remove Holiday")));
    let (i, _, _, ejects) = stick_row(&s).unwrap();
    assert!(!ejects);
    assert!(on_side(&mut s, i) == EventOutcome::Idle);
}

#[test]
fn eject_with_no_service_to_answer_takes_the_card_away() {
    set_scale(4);
    let mut s = state(900, Some(drive(true, "")));
    let (i, ..) = stick_row(&s).unwrap();
    assert!(on_side(&mut s, i) == EventOutcome::Repaint);
    assert!(s.stick.card.is_none());
}

#[test]
fn a_window_too_short_withholds_the_stick_card() {
    set_scale(4);
    assert!(stick_row(&state(900, Some(drive(true, "")))).is_some());
    assert!(stick_row(&state(420, Some(drive(true, "")))).is_none());
}

#[test]
fn the_card_is_painted_in_its_band() {
    set_scale(4);
    let s = state(
        900,
        Some(drive(
            true,
            "Writing to USB drives isn't available yet, so this drive opens read-only",
        )),
    );
    let (_, y, h, _) = stick_row(&s).unwrap();
    let (w, hh) = (s.win_w, s.win_h);
    let mut px = vec![0u32; (w * hh) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: hh };
    paint_sidebar(&s, &mut fb);
    let mut empty = vec![0u32; (w * hh) as usize];
    let mut fb0 = PaintBuffer { pixels: &mut empty, stride_words: w, width: w, height: hh };
    paint_sidebar(&state(900, None), &mut fb0);
    let side = files_screen_proofs::fm::layout::metrics().sidebar_w;
    let differs = (y..y + h)
        .any(|row| (0..side).any(|x| px[(row * w + x) as usize] != empty[(row * w + x) as usize]));
    assert!(differs, "nothing drawn for the stick");
}

#[test]
fn a_service_that_stops_answering_is_let_be_for_a_doubling_run() {
    let mut c = StickCard::new();
    assert!(c.due());
    c.answered(Some(drive(true, "")));
    assert!(c.missed(), "the card goes with the answer");
    let mut skips = Vec::new();
    for _ in 0..6 {
        let mut n = 0;
        while !c.due() {
            n += 1;
        }
        skips.push(n);
        c.missed();
    }
    assert_eq!(skips, [1, 2, 4, 8, 16, 16]);
    c.answered(None);
    assert!(c.due());
}
