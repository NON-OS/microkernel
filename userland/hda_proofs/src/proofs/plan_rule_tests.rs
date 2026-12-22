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
//! Choosing outputs and the paths to them on real codec layouts.
//! Each rule of the output planner on a codec built for it: an output
//! senses presence only on a jack whose pin detects it and whose
//! configuration does not override it; only analog output pins are
//! driven, in association and sequence order; a codec with no output
//! pins is no output, not a display codec; and a route passes only
//! analog mixers and selectors, within six widgets, never through a
//! loop or node 0, to an analog DAC.

use crate::controller::codec::plan::{plan, Class};
use crate::proofs::fixtures::{codec, dac, mixer, pin, Desc, PCM_48K16, PIN_OUT_WCAPS};
use crate::proofs::plan_tests::analog;

const HP: u32 = 0x0221_1020;
const SPEAKER: u32 = 0x9017_0110;
const OUT_DETECT: u32 = 0x14;

fn desc(widgets: Vec<crate::controller::codec::widget::Widget>) -> Desc {
    Desc { vendor: 0x10ec_0000, subsystem: 0, gpio: 0, widgets }
}

fn senses(caps: u32, cfg: u32) -> bool {
    let p = analog(&desc(vec![dac(0x02, PCM_48K16), pin(0x21, PIN_OUT_WCAPS, caps, cfg, &[0x02])]));
    let out = p.iter().next().expect("one output");
    out.senses
}

#[test]
fn presence_is_sensed_only_on_a_detecting_jack_not_overridden() {
    assert!(senses(OUT_DETECT, HP), "a headphone jack that detects");
    assert!(!senses(0x10, HP), "a pin without presence detect");
    assert!(!senses(OUT_DETECT, HP | 0x8000_0000), "a fixed device");
    assert!(!senses(OUT_DETECT, HP | 0x100), "presence overridden");
}

#[test]
fn only_analog_output_pins_are_driven() {
    let input = desc(vec![dac(0x02, PCM_48K16), pin(0x14, PIN_OUT_WCAPS, 0x20, SPEAKER, &[0x02])]);
    assert_eq!(plan(&codec(&input, 0)), Class::NoOutput, "a pin that cannot output");
    let hdmi = desc(vec![dac(0x02, PCM_48K16), pin(0x14, PIN_OUT_WCAPS, 0x90, SPEAKER, &[0x02])]);
    assert_eq!(plan(&codec(&hdmi, 0)), Class::DigitalOnly, "an HDMI pin");
    assert_eq!(plan(&codec(&desc(vec![dac(0x02, PCM_48K16)]), 0)), Class::NoOutput, "no pins");
}

#[test]
fn outputs_of_a_kind_come_in_association_and_sequence_order() {
    let d = desc(vec![
        dac(0x02, PCM_48K16),
        dac(0x03, PCM_48K16),
        pin(0x14, PIN_OUT_WCAPS, 0x10, SPEAKER | 0x20, &[0x02]),
        pin(0x15, PIN_OUT_WCAPS, 0x10, SPEAKER, &[0x03]),
    ]);
    let pins: Vec<u8> = analog(&d).iter().map(|o| o.pin()).collect();
    assert_eq!(pins, vec![0x15, 0x14]);
}

#[test]
fn a_route_takes_an_analog_dac_and_never_a_pin_as_a_hop() {
    let mut digital = dac(0x02, PCM_48K16);
    digital.wcaps |= 1 << 9;
    let d = desc(vec![
        digital,
        dac(0x03, PCM_48K16),
        pin(0x14, PIN_OUT_WCAPS, 0x10, SPEAKER, &[0x02, 0x03]),
    ]);
    assert_eq!(analog(&d).iter().next().map(|o| o.path.dac()), Some(0x03));
    let through_pin = desc(vec![
        dac(0x02, PCM_48K16),
        pin(0x18, PIN_OUT_WCAPS, 0x20, 0x4111_11f0, &[0x02]),
        pin(0x14, PIN_OUT_WCAPS, 0x10, SPEAKER, &[0x18]),
    ]);
    assert_eq!(plan(&codec(&through_pin, 0)), Class::NoOutput);
}

#[test]
fn a_route_is_at_most_six_widgets_long() {
    let chain = |hops: u8| {
        let mut w = vec![dac(0x02, PCM_48K16)];
        w.extend((0..hops).map(|i| mixer(0x30 + i, &[if i == 0 { 0x02 } else { 0x2f + i }])));
        w.push(pin(0x14, PIN_OUT_WCAPS, 0x10, SPEAKER, &[0x2f + hops]));
        plan(&codec(&desc(w), 0))
    };
    assert!(matches!(chain(4), Class::Analog(_)), "pin, four mixers, DAC");
    assert_eq!(chain(5), Class::NoOutput, "pin, five mixers, DAC");
}

#[test]
fn a_self_listing_mixer_and_node_zero_end_as_no_output() {
    let looped =
        desc(vec![mixer(0x20, &[0x20; 24]), pin(0x14, PIN_OUT_WCAPS, 0x10, SPEAKER, &[0x20])]);
    assert_eq!(plan(&codec(&looped, 0)), Class::NoOutput, "not a spent budget");
    let zero = desc(vec![dac(0x00, PCM_48K16), pin(0x14, PIN_OUT_WCAPS, 0x10, SPEAKER, &[0x00])]);
    assert_eq!(plan(&codec(&zero, 0)), Class::NoOutput, "node 0 is the root, no widget");
}
