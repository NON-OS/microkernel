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
//! The takeover and what the driver says of itself: every enabled scanout
//! an output showing a zeroed surface of the size of the host; CAPS, MODES and
//! STATE as the wire defines them for virtio-gpu.

use std::cell::RefCell;
use std::rc::Rc;

use nonos_gfx_wire::body::caps::{HINTS, MODE_RANGE, MODE_SET};
use nonos_gfx_wire::body::mode::{CURRENT, FROM_DEVICE, PREFERRED};
use nonos_gfx_wire::body::state::SCANNING_OUT;
use nonos_gfx_wire::{kind, ops, Caps, Modes, State};
use nonos_libc::{dma_reset, dma_spans, off_yield, on_yield};

use super::ask::ask;
use super::kit::{backed_live, shown};
use super::rig::{rig, rig_on, rig_with};
use crate::constants::{VG_CMD_RESOURCE_FLUSH, VG_CMD_SET_SCANOUT};
use crate::display::take::take;
use crate::setup::scanouts::seed;
use crate::state::{FenceCounter, ScanoutTable};
use crate::tests::harness::harness;
use crate::tests::host::state::Host;

#[test]
fn every_enabled_scanout_is_an_output_showing_a_zeroed_surface() {
    let mut r = rig_with(&[(1024, 768), (0, 0), (800, 600)]);
    for (s, n) in [(0, 1024 * 768), (2, 800 * 600)] {
        let px = shown(&r, s).expect("taken");
        assert!(px.len() == n && px.iter().all(|&p| p == 0), "scanout {s} zero, whole");
    }
    assert!(shown(&r, 1).is_none() && backed_live(&r));
    let caps = Caps::decode(&ask(&mut r, ops::CAPS, 0, &[]).1).unwrap();
    assert_eq!((caps.kind, caps.outputs), (kind::VIRTIO_GPU, 2));
    assert_eq!(caps.flags, MODE_SET | MODE_RANGE | HINTS);
    let st = State::decode(&ask(&mut r, ops::STATE, 1, &[]).1).unwrap();
    assert_eq!((st.width, st.height, st.hint_width, st.flags), (800, 600, 800, SCANNING_OUT));
}

#[test]
fn modes_lead_with_the_host_s_size_shown_now() {
    let mut r = rig();
    let m = Modes::decode(&ask(&mut r, ops::MODES, 0, &[]).1).unwrap();
    let all = m.as_slice();
    assert_eq!(all.len(), 1, "the host's size, also the one shown");
    assert_eq!((all[0].width, all[0].height), (640, 480));
    assert_eq!(all[0].flags, PREFERRED | FROM_DEVICE | CURRENT);
    assert!(ask(&mut r, ops::MODES, 1, &[]).0 < 0, "no second output");
}

#[test]
fn a_head_needs_its_first_flush_before_it_is_reported() {
    let host = Rc::new(RefCell::new(Host::default()));
    {
        let mut h = host.borrow_mut();
        h.displays[1] = (800, 600);
        // Display info, create, attach, transfer and set precede the flush.
        h.refuse_at = Some(6);
    }
    let mut r = rig_on(host);
    let caps = Caps::decode(&ask(&mut r, ops::CAPS, 0, &[]).1).unwrap();
    let h = r.host.borrow();
    assert_eq!(h.log[5].kind, VG_CMD_RESOURCE_FLUSH);
    assert!(!h.log[5].landed);
    assert_eq!(caps.outputs, 1, "only the head whose first flush landed is reported");
    assert_eq!(h.scanouts[0], 0, "the failed head was detached");
    assert!(h.shown(1).is_some());
}

#[test]
fn a_refused_detach_keeps_the_backing_for_bring_up_reset() {
    dma_reset();
    let h = harness();
    let (table, fences) = (ScanoutTable::new(), FenceCounter::new());
    let host = Rc::new(RefCell::new(Host::default()));
    host.borrow_mut().refuse_at = Some(6);
    let (device, region) = (Rc::clone(&host), h.region);
    on_yield(move || {
        let mut device = device.borrow_mut();
        if device.steps() == 6 {
            device.refuse_at = Some(7);
        }
        device.serve(&region);
    });
    let outcome = seed(&h.queue, &table, &fences)
        .and_then(|_| take((h.queue, fences), (7, 1), &table, Default::default()));
    off_yield();
    let error = outcome.err();
    let spans = dma_spans();
    let mut host = host.borrow_mut();
    let backing = host.res[&host.scanouts[0]].backing;

    assert_eq!(error, Some("virtio-gpu: set_scanout rejected"));
    assert_eq!(host.log[5].kind, VG_CMD_RESOURCE_FLUSH);
    assert_eq!(host.log[6].kind, VG_CMD_SET_SCANOUT);
    assert!(!host.log[5].landed && !host.log[6].landed);
    let (address, len) = backing.expect("device still owns the backing");
    assert!(spans.iter().any(|&(_, start, bytes)| start == address && bytes >= u64::from(len)));

    host.reset_device();
    assert!(host.res.is_empty() && host.shown(0).is_none());
    dma_reset();
}
