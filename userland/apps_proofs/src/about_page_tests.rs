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

//! The page of a step and of a program, and the bar that says how far a list
//! is scrolled, and the mark over the board.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::mono_width;

use crate::about::data::boots::{good, judged, programs, signed, CLEAN, P};
use crate::about::data::proofs::judge::facts::Facts;
use crate::about::data::proofs::judge::share::Share;
use crate::about::data::proofs::judge::step::Item;
use crate::about::ui::proofs::bar::thumb;
use crate::about::ui::proofs::filled;
use crate::about::ui::proofs::page::cut;
use crate::about::ui::proofs::sizes::Sizes;
use crate::about::view::{program_page, step_page, Block, Page};

fn labels(p: &Page) -> Vec<&str> {
    let of = |b: &Block| match b {
        Block::Text(l, _) | Block::Value(l, _) => *l,
        Block::Command(_) => "command",
    };
    p.blocks.iter().map(of).collect()
}

#[test]
fn the_page_of_a_step_carries_its_line_its_values_and_its_limits() {
    let b = judged(&good(), &signed());
    for s in b.steps() {
        let p = step_page(s, b.keys);
        assert_eq!((p.state, p.word, &p.reason), (s.state, s.word, &s.reason));
        let l = labels(&p);
        assert_eq!(l[..2], ["Checked", "Against"], "{:?}", s.item);
        assert!(l.contains(&"Not covered") && l.contains(&"On another machine"));
        assert!(s.values.iter().all(|v| l.contains(&v.label)));
        // The kernel keeps no time for what ran before it, and that is said.
        let early = [Item::Loader, Item::Signature, Item::Rollback, Item::Proof, Item::Kernel];
        assert_eq!(l.contains(&"When"), early.contains(&s.item), "{:?}", s.item);
    }
}

#[test]
fn the_page_of_a_program_gives_a_command_only_when_it_is_proven() {
    let list = programs(&[&CLEAN[..], &[P(9, "rogue", 1 << 63 | 1, None)]].concat());
    let b = judged(&Facts { programs: Some(list), ..good() }, &signed());
    let page = |pid| program_page(b.programs.iter().find(|r| r.pid == pid).unwrap(), b.keys);
    let vfs = page(2);
    assert!(vfs.blocks.contains(&Block::Command(
        "nonos-proof-verify capsule --root ROOT --image PROGRAM --caps 19 TRAILER".into()
    )));
    let rogue = page(9);
    assert_eq!(labels(&rogue), ["May do now", "Capability word", "Process", "Started"]);
    assert_eq!(rogue.blocks[0], Block::Text("May do now", "CoreExec, and 1 not named here".into()));
    assert_eq!(labels(&page(0)), ["Measurement (BLAKE3)"], "the firmware is no program");
}

#[test]
fn a_page_shows_what_a_program_holds_now_and_what_it_was_admitted_with() {
    let mut list = programs(&CLEAN);
    list.listed[1].live.as_mut().unwrap().caps = 9;
    let b = judged(&Facts { programs: Some(list), ..good() }, &signed());
    let page = program_page(b.programs.iter().find(|r| r.pid == 2).unwrap(), b.keys);
    for value in [("Capability word", "0x9"), ("Word at admission", "0x19")] {
        assert!(page.blocks.contains(&Block::Value(value.0, value.1.into())), "{value:?}");
    }
    let command = "nonos-proof-verify capsule --root ROOT --image PROGRAM --caps 19 TRAILER";
    assert!(page.blocks.contains(&Block::Command(command.into())), "the leaf holds the admitted");
}

#[test]
fn the_bar_shows_only_when_more_is_there_and_ends_at_the_foot() {
    assert_eq!(thumb(300, 100, 100, 0), None);
    assert_eq!(thumb(300, 100, 0, 0), None);
    assert_eq!(thumb(300, 400, 200, 0), Some((0, 150)));
    assert_eq!(thumb(300, 400, 200, 200), Some((150, 150)));
    assert_eq!(thumb(300, 400, 200, 9_999), Some((150, 150)), "held to the end");
    let (y, h) = thumb(300, u32::MAX, 200, u32::MAX).unwrap();
    assert_eq!((h, y + h), (25, 300), "never too thin to see");
}

#[test]
fn no_line_of_a_value_is_wider_than_its_column_and_nothing_is_lost() {
    let command = "nonos-proof-verify capsule --root ROOT --image PROGRAM --caps 1819 TRAILER";
    let hash = "0123456789abcdef".repeat(4);
    for (win, h) in [(980, 640), (1230, 806), (1920, 1040), (3840, 2080)] {
        let sizes = Sizes::of(win, h);
        for w in 200..1_400 {
            for v in [command, hash.as_str(), "Tor"] {
                let lines: Vec<&str> = cut(v, w, &sizes).collect();
                let wide = lines.iter().map(|l| mono_width(l, sizes.value)).max().unwrap();
                assert!(wide as u32 <= w, "{v} is {wide} wide in {w}");
                let bare = |t: &str| t.replace(' ', "");
                assert_eq!(bare(&lines.concat()), bare(v));
            }
        }
    }
}

#[test]
fn the_mark_keeps_its_shape_and_is_cyan_only_where_steps_are_proven() {
    let (w, h) = (filled::width(120), 120);
    let draw = |proven| {
        let mut px = vec![0u32; (w * h) as usize];
        let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
        filled::paint(&mut fb, (0, 0), h, &Share { proven, failed: 0, of: 7 });
        px
    };
    let shape = |px: &[u32]| px.iter().map(|&p| p != 0).collect::<Vec<_>>();
    let cyan = |px: &[u32]| px.iter().filter(|&&p| p == roles().accent.argb()).count();
    let all: Vec<Vec<u32>> = (0..=7).map(draw).collect();
    assert_eq!(cyan(&all[0]), 0);
    for (less, more) in all.iter().zip(&all[1..]) {
        assert!(shape(less) == shape(more), "the shape is the mark, whatever it is filled with");
        assert!(cyan(less) < cyan(more));
    }
}
