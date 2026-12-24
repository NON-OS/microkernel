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

//! On a machine with too little free memory, as under 256 MiB, the kernel
//! refuses the card's DMA memory: the console says so in plain words, the
//! open fails without a panic and without Bus Master, and the host is given
//! back, for an eMMC and for an SD card's removable slot alike.

use nonos_libc::Call;
use nonos_libc::{grant_short, refuse, refused_without_bus_master, released_last, said, seen};

use super::open_tests::{found, DEAD_TABLE, SLOT};
use crate::emmc::error::EmmcError;
use crate::emmc::pci::Kind;
use crate::emmc::platform::{open, open_removable};
use crate::model::{sd_slot, Armed, CardCfg, HostCfg};

const PLAIN: &str = "driver.emmc: the kernel refused the memory for the card's transfers; \
                     too little memory is free, so the card is not used";

fn said_plainly() {
    let said = said();
    assert!(said.iter().any(|l| l == PLAIN), "{said:#?}");
    assert!(!said.iter().any(|l| l.contains("DMA region refused")), "{said:#?}");
}

fn given_back() {
    let seen = seen();
    refused_without_bus_master(&seen);
    released_last(&seen);
}

#[test]
fn an_emmc_given_no_memory_says_so_plainly_and_gives_its_host_back() {
    Armed::left_running(HostCfg::default(), CardCfg::default(), DEAD_TABLE);
    refuse(Call::DmaMap);
    assert_eq!(open(&found(Kind::IntelEmmc, SLOT)).err(), Some(EmmcError::Broker(-12)));
    said_plainly();
    given_back();
}

#[test]
fn an_sd_slot_given_no_memory_says_so_plainly_and_gives_its_host_back() {
    Armed::left_running(sd_slot(), CardCfg::default(), DEAD_TABLE);
    refuse(Call::DmaMap);
    let got = open_removable(&found(Kind::Generic, SLOT)).err();
    assert_eq!(got, Some(EmmcError::Broker(-12)));
    said_plainly();
    given_back();
}

#[test]
fn a_grant_short_of_the_transfer_buffer_is_said_the_same_way() {
    Armed::left_running(HostCfg::default(), CardCfg::default(), DEAD_TABLE);
    grant_short(4096);
    assert_eq!(open(&found(Kind::IntelEmmc, SLOT)).err(), Some(EmmcError::Broker(-12)));
    said_plainly();
    given_back();
}
