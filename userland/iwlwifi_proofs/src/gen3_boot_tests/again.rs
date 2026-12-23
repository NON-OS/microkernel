// NONOS Operating System (AGPL-3.0-or-later)

//! A firmware restart, on the model card: the device stopped, booted again
//! in the same regions, and brought up at the same station address, so the
//! access point sees the same station when net.core joins it again.

use super::answers::firmware_answers;
use super::rig::{board, polls, rig, so, SO_GF};
use crate::gen3::bringup::boot;
use crate::gen3::cmds::*;
use crate::gen3::dev::Dev;
use crate::gen3::dram_map::classify;
use crate::gen3::layout::Memory;
use crate::gen3::start::stop_device;
use crate::gen3::ucode::Ucode;
use crate::gen3::up::up;
use crate::gen3_model::Mem;

#[test]
fn a_restart_comes_up_again_at_the_same_station_address() {
    let r = rig();
    let ucode = Ucode::parse(SO_GF).unwrap();
    r.model.s.borrow_mut().responder =
        Some(firmware_answers(ucode.capa(CAPA_MCC_UPDATE_11AX_SUPPORT)));
    let mut c = polls();
    let layout = classify(SO_GF);
    let fw: Vec<&Mem> = r.fw.iter().map(|m| m.as_ref()).collect();
    let mem = Memory { ctrl: r.model.ctrl.as_ref(), rbs: r.model.rbs.as_ref(), fw: &fw };
    let drawn = [0x5E, 0x11, 0x22, 0x33, 0x44, 0x55];
    let mut dev = Dev::new(&r.model, r.model.ctrl.as_ref(), r.model.rbs.as_ref());
    boot(&mut dev, &mut c, &mem, &layout, &ucode, &board()).expect("alive");
    let first = up(&mut dev, &mut c, &ucode, &so(), drawn).expect("up");
    assert!(stop_device(&r.model, &mut c, dev.csr), "the device stopped");
    let mut dev = Dev::new(&r.model, r.model.ctrl.as_ref(), r.model.rbs.as_ref());
    boot(&mut dev, &mut c, &mem, &layout, &ucode, &board()).expect("alive again");
    let again = up(&mut dev, &mut c, &ucode, &so(), drawn).expect("up again");
    assert_eq!(again, first, "the same channels and regulatory domain");
    let cmds = r.model.s.borrow().commands.clone();
    let macs: Vec<&[u8]> = cmds
        .iter()
        .filter(|s| (s.group, s.cmd) == (MAC_CONF_GROUP, MAC_CONFIG_CMD))
        .map(|s| &s.payload[12..18])
        .collect();
    assert_eq!(macs, [&drawn[..], &drawn[..]], "one interface each boot, at one address");
}
