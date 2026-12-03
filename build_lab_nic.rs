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
//! The lab card's PCI location, fixed when the kernel is built.
//!
//! A lab build (nonos-lab-raw-net) lets net.raw send and capture on one
//! card, which driver.virtio_net1 alone may claim. Which card that is must
//! not depend on the order the bus is enumerated in: a reordered bus, an
//! added card or a firmware that lists functions differently would hand the
//! person's own uplink to the lab driver, and net.raw would capture their
//! traffic. So the lab profile names the card's location, NONOS_LAB_NIC_BDF,
//! and it is compiled into the kernel, in its measured bytes. A lab build
//! without one does not build; a location given to any other build is a
//! mistake, and does not build either.

use std::env;
use std::fs;
use std::path::PathBuf;

use crate::build_lab_nic_rule::parse_bdf;
use crate::build_lab_setting::lab_setting;

pub(crate) fn stage_lab_nic() {
    println!("cargo:rerun-if-env-changed=NONOS_LAB_NIC_BDF");
    let lab = env::var_os("CARGO_FEATURE_NONOS_LAB_RAW_NET").is_some();
    let given = env::var("NONOS_LAB_NIC_BDF").ok();
    let text = match (lab, given) {
        (true, Some(given)) => {
            let Some((segment, bus, device, function)) = parse_bdf(&given) else {
                panic!(
                    "NONOS_LAB_NIC_BDF={given:?} is not a PCI location (bus:device.function, hex)"
                );
            };
            let (addr, nets) = (lab_setting("NONOS_LAB_ADDR"), lab_setting("NONOS_LAB_NETS"));
            format!(
                "/// The lab card's PCI location: segment, bus, device, function.\n\
                 pub(crate) const LAB_NIC: (u16, u8, u8, u8) = ({segment:#06x}, {bus:#04x}, {device:#04x}, {function:#03x});\n\
                 /// The lab card's own address, and the networks net.raw may send to.\n\
                 pub(crate) const LAB_ADDR: &str = {addr:?};\n\
                 pub(crate) const LAB_NETS: &str = {nets:?};\n"
            )
        }
        (true, None) => panic!(
            "nonos-lab-raw-net needs NONOS_LAB_NIC_BDF, the lab card's PCI location; \
             the lab driver never picks a card by the order the bus lists them"
        ),
        (false, Some(_)) => {
            panic!("NONOS_LAB_NIC_BDF is set for a kernel without nonos-lab-raw-net")
        }
        (false, None) => return,
    };
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("lab_nic.rs");
    fs::write(out, text).expect("write lab_nic.rs");
}
