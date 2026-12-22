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

//! Any codec description, as a codec's firmware may report one, planned
//! by the driver's own `plan`. Nothing panics and the plan is the same
//! twice. Every output's route starts at an analog output pin of its kind
//! and ends at an analog DAC that plays 48 kHz 16-bit, through mixers and
//! selectors only, each hop the input its widget's list names at that
//! index, no widget twice; outputs come speakers first, each pin once, and
//! two routes through one selector have it pass the same input. A codec
//! called display-only has output pins and all of them digital.

#![no_main]

#[path = "../../../capsule_driver_hda/src/constants/mod.rs"]
mod constants;
#[path = "../../../capsule_driver_hda/src/controller/codec"]
mod codec {
    pub mod assign;
    pub mod deepen;
    pub mod described;
    pub mod hop;
    pub mod out_pins;
    pub mod path;
    pub mod pincfg;
    pub mod plan;
    pub mod search;
    pub mod widget;
}
mod codec_plan_model;

use codec::hop::{exclusive, opens_input_amp};
use codec::path::MAX_DEPTH;
use codec::plan::{plan, Class};
use constants::{
    AMP_INDEX_COUNT, PINCAP_OUT, PINCAP_PRES_DETECT, WIDGET_TYPE_DAC, WIDGET_TYPE_PIN,
};
use constants::{WIDGET_TYPE_MIXER, WIDGET_TYPE_SELECTOR};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let c = codec_plan_model::codec(data);
    let class = plan(&c);
    assert_eq!(class, plan(&c), "the same codec planned twice");
    let outs =
        |w: &&codec::widget::Widget| w.ty() == WIDGET_TYPE_PIN && w.pin_caps & PINCAP_OUT != 0;
    let plan = match class {
        Class::Analog(p) => p,
        Class::DigitalOnly => {
            let mut pins = c.all().iter().filter(outs).peekable();
            assert!(pins.peek().is_some() && pins.all(|w| w.is_digital()));
            return;
        }
        Class::NoOutput | Class::OverBudget => return,
    };
    let mut seen: Vec<(u8, u8)> = Vec::new();
    let mut last_kind = None;
    for o in plan.iter() {
        assert!(last_kind <= Some(o.kind as u8), "outputs out of kind order");
        last_kind = Some(o.kind as u8);
        let p = o.path;
        let len = usize::from(p.len);
        assert!((2..=MAX_DEPTH).contains(&len), "a route of {len}");
        let pin = c.get(p.nodes[0]).expect("the pin is in the codec");
        assert!(outs(&pin) && !pin.is_digital() && pin.pin_cfg.out_kind() == Some(o.kind));
        let cfg = pin.pin_cfg;
        let senses =
            pin.pin_caps & PINCAP_PRES_DETECT != 0 && cfg.is_jack() && !cfg.presence_overridden();
        assert_eq!(o.senses, senses);
        assert!(plan.iter().filter(|q| q.pin() == o.pin()).count() == 1, "a pin twice");
        for i in 0..len {
            let w = c.get(p.nodes[i]).expect("every node is in the codec");
            assert!(!w.is_digital() && !p.nodes[..i].contains(&p.nodes[i]));
            if i + 1 == len {
                assert!(w.ty() == WIDGET_TYPE_DAC && w.plays_48k16(), "ends off a DAC");
                continue;
            }
            if i > 0 {
                assert!([WIDGET_TYPE_MIXER, WIDGET_TYPE_SELECTOR].contains(&w.ty()));
            }
            let s = usize::from(p.sel[i]);
            assert_eq!(w.connections().get(s), Some(&p.nodes[i + 1]), "a hop off the list");
            assert!(!opens_input_amp(w) || s < AMP_INDEX_COUNT as usize);
            if exclusive(w) {
                let other = seen.iter().find(|&&(n, _)| n == w.nid);
                assert!(other.is_none_or(|&(_, sel)| sel == p.sel[i]), "a selector torn two ways");
                seen.push((w.nid, p.sel[i]));
            }
        }
    }
});
