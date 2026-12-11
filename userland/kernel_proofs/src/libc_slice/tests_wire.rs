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
//! the slice forms of libc (libc/src/slice),
//! The wire constants of libc broker and surface types, as capsules and
//! the kernel read them: each flag one bit of its own, each kind its own
//! value, the input kinds the dense run abi/wire.toml lists.

use super::broker::*;
use super::surface_registry::*;

fn one_bit_each(flags: &[u64]) {
    let mut seen = 0u64;
    for &f in flags {
        assert!(f.is_power_of_two(), "{f:#x}");
        assert_eq!(seen & f, 0, "{f:#x} twice");
        seen |= f;
    }
}

#[test]
fn bar_and_device_flags_are_one_bit_each_and_kinds_distinct() {
    one_bit_each(&[BAR_FLAG_PREFETCH, BAR_FLAG_MEM64, BAR_FLAG_FIXED].map(u64::from));
    one_bit_each(
        &[
            DEVICE_FLAG_CLAIMED,
            DEVICE_FLAG_DISABLED,
            DEVICE_FLAG_EXTERNAL,
            DEVICE_FLAG_DEPS_UNMET,
            DEVICE_FLAG_IRQ_EDGE,
            DEVICE_FLAG_IRQ_ACTIVE_LOW,
            DEVICE_FLAG_DMA_NONCOHERENT,
        ]
        .map(u64::from),
    );
    assert_eq!([BAR_KIND_NONE, BAR_KIND_MMIO, BAR_KIND_PIO], [0, 1, 2]);
    assert_eq!(NUMA_UNKNOWN, 0xFF);
    assert_eq!(Bar::empty().kind, BAR_KIND_NONE);
    assert_eq!(DeviceRecord::empty().bar_count, 0);
}

#[test]
fn input_kinds_are_the_dense_run_the_wire_lists() {
    let kinds = [
        INPUT_KIND_KEY_DOWN,
        INPUT_KIND_KEY_UP,
        INPUT_KIND_POINTER_REL,
        INPUT_KIND_POINTER_ABS,
        INPUT_KIND_WHEEL,
        INPUT_KIND_BUTTON_DOWN,
        INPUT_KIND_BUTTON_UP,
        INPUT_KIND_TOUCH,
        INPUT_KIND_PAD_BUTTON_DOWN,
        INPUT_KIND_PAD_BUTTON_UP,
        INPUT_KIND_PAD_AXIS,
    ];
    let mut i = 0;
    while i < kinds.len() {
        assert_eq!(usize::from(kinds[i]), i);
        i += 1;
    }
    assert_eq!(SURFACE_FORMAT_ARGB8888, 1);
}
