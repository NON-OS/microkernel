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

//! Identification over every one of the 65536 device ids: a listed id is
//! taken with its family, every other id is refused by name.

use nonos_amdgpu::pci::{DISCRETE, INTEGRATED, VENDOR_AMD};
use nonos_amdgpu::{identify, Family, Function, Rdna, Refusal};

fn display(device: u16) -> Function {
    Function { vendor: VENDOR_AMD, device, class: 0x03 }
}

#[test]
fn every_device_id_is_taken_or_refused_by_name() {
    let (mut taken, mut apu, mut unknown) = (0, 0, 0);
    for device in 0..=u16::MAX {
        let listed = DISCRETE.iter().find(|(id, _)| *id == device).map(|e| e.1);
        let integrated = INTEGRATED.iter().find(|(id, _)| *id == device).map(|e| e.1);
        match (identify(&display(device)), listed, integrated) {
            (Ok(f), Some(want), None) => {
                assert_eq!(f, want);
                taken += 1;
            }
            (Err(Refusal::Integrated { device: d, name }), None, Some(want)) => {
                assert_eq!((d, name), (device, want));
                apu += 1;
            }
            (Err(Refusal::UnknownDevice { device: d }), None, None) => {
                assert_eq!(d, device);
                unknown += 1;
            }
            (got, l, i) => panic!("{device:#06x}: {got:?} with listed {l:?}, integrated {i:?}"),
        }
    }
    assert_eq!(taken, DISCRETE.len());
    assert_eq!(apu, INTEGRATED.len());
    assert_eq!(taken + apu + unknown, 65536);
}

#[test]
fn no_id_is_listed_twice() {
    let mut ids: Vec<u16> = DISCRETE.iter().map(|e| e.0).chain(INTEGRATED.iter().map(|e| e.0)).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n);
}

#[test]
fn every_family_has_an_id_and_its_generation() {
    for f in Family::ALL {
        assert!(DISCRETE.iter().any(|e| e.1 == f), "{f:?} has no id");
        let (major, _, _) = f.gc_version();
        let want = if major == 10 { Rdna::Two } else { Rdna::Three };
        assert_eq!(f.rdna(), want, "{f:?}");
    }
}

#[test]
fn another_vendor_is_refused_before_its_id_is_read() {
    for vendor in [0x10DE, 0x8086, 0x1022, 0x0000, 0xFFFF] {
        let f = Function { vendor, device: 0x73BF, class: 0x03 };
        assert_eq!(identify(&f), Err(Refusal::NotAmd { vendor }));
    }
}

#[test]
fn an_amd_function_of_another_class_is_refused() {
    for class in (0..=u8::MAX).filter(|c| *c != 0x03) {
        let f = Function { vendor: VENDOR_AMD, device: 0x744C, class };
        assert_eq!(identify(&f), Err(Refusal::NotDisplay { class }));
    }
}
