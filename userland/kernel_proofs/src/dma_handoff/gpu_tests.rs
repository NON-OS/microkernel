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

//! A desktop with a discrete GPU, whose second function is its HDMI audio,
//! under an overflowed record: the audio is stopped, not kept out, so the
//! GPU's group still admits the GPU driver; audio that will not stop is
//! kept out by name, and the GPU's claim is then refused for it.

use super::dma::DMA_FLAG_OVERFLOW;
use super::dma_pass::DmaHw;
use super::machines::{f, machine, record, Machine};
use super::pass_tests::pass;

const GPU: (u16, u8, u8) = (0, 1, 0);
const AUDIO: (u16, u8, u8) = (0, 1, 1);
const FB: (u64, u64) = (0xE000_0000, 0x7E_9000);

fn desktop(audio_stuck: bool) -> Machine {
    let mut gpu = f(0, 1, 0, 0x03, 0x80);
    gpu.ep.header = 0x80;
    gpu.bars = vec![(0xE000_0000, 0x1000_0000)];
    let mut audio = f(0, 1, 1, 0x04, 0x80);
    audio.ep.header = 0x80;
    audio.stuck = audio_stuck;
    let funcs = vec![f(0, 0, 0, 0x06, 0), gpu, audio, f(0, 2, 0, 0x01, 0)];
    let list: Vec<_> = (0..16u8).map(|i| (0u16, 0x10 + i, 0u8, 2u8)).collect();
    let mut rec = record(&list, (0, 0));
    rec.flags = DMA_FLAG_OVERFLOW;
    machine(funcs, vec![], Some(FB), rec)
}

#[test]
fn the_gpus_audio_is_stopped_and_its_group_admits_the_gpu() {
    let mut m = desktop(false);
    let p = pass(&mut m);
    assert_eq!(m.owner, Some(GPU));
    assert!(m.stopped().contains(&AUDIO));
    assert!(!m.blocked(AUDIO) && !m.blocked(GPU));
    assert!(m.blocked((0, 2, 0)), "the disk controller, as for any overflowed record");
    assert_eq!(p.left, 2, "the host bridge and the GPU");
}

#[test]
fn audio_that_will_not_stop_is_kept_out_by_name() {
    let mut m = desktop(true);
    pass(&mut m);
    assert!(m.blocked.contains(&AUDIO) && m.blocked(AUDIO));
    assert!(!m.blocked(GPU));
}

#[test]
fn untrusted_the_owners_other_functions_are_stopped_and_the_rest_blocked() {
    use super::dma_plan::{action, DmaAction, Endpoint};
    use super::dma_verdict::DmaAccepted;
    let acc = DmaAccepted { entries_trusted: false, unstopped: 0, scanout: None, preboot: 0 };
    let r = super::tests::good();
    let at = |segment, bus, devfn| Endpoint {
        segment,
        bus,
        devfn,
        class: 4,
        subclass: 0,
        header: 0x80,
        vmd: false,
        root: false,
    };
    let owner = Some(GPU);
    assert_eq!(action(&acc, &r, &at(0, 1, 1), owner), DmaAction::Stop);
    assert_eq!(action(&acc, &r, &at(0, 2, 0), owner), DmaAction::Block);
    assert_eq!(action(&acc, &r, &at(1, 1, 1), owner), DmaAction::Block, "another segment");
    assert_eq!(action(&acc, &r, &at(0, 1, 1), None), DmaAction::Block, "no owner found");
}
