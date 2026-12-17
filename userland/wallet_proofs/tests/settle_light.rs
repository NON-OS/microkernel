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
//! Settle reads mainnet at a head the sync committee signed. Hosts here
//! serve mainnet light client data: settle walks from period 1937 to the
//! head signed in 1939, keeps the newest signed head, refuses a changed one.

extern crate alloc;

#[path = "../../capsule_nox_settle/src/chain/beacon_paths.rs"]
mod beacon_paths;
#[path = "../../capsule_nox_settle/src/chain/light.rs"]
mod light;

use light::light_head;
use nonos_settle_proto::{EIO, EPROTO};

type Light = Option<nonos_beacon_light::Store>;

const BOOTSTRAP: &str =
    include_str!("../../nonos_beacon_light/tests/fixtures/bootstrap_15867904.json");
const UPDATES: &str = include_str!("../../nonos_beacon_light/tests/fixtures/updates_1937.json");
const FINALITY: &str =
    include_str!("../../nonos_beacon_light/tests/fixtures/finality_15891912.json");
const CHECKPOINT: &str = "173df03aed0a96410ca4008cfd5b571d7ec951c0fe5ebbf6bd1fc63f8e0b4e44";
const OLDER: &str = include_str!("settle_light/finality_15892128.json");
const NEWER: &str = include_str!("settle_light/finality_15892163.json");
const HEAD_ROOT: &str = "a4476a357772cc62ea7c5b49db2b8ebad7727d72e1edd1e2352e6a094ed63495";

fn hex32(s: &str) -> [u8; 32] {
    core::array::from_fn(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
}

/// A beacon host: its finality update, and the paths it was asked.
struct Host {
    finality: String,
    asked: Vec<String>,
}

fn host(finality: &str) -> Host {
    Host { finality: finality.to_string(), asked: Vec::new() }
}

/// A host that sends the head with its execution state root changed.
fn liar() -> Host {
    host(&FINALITY.replacen(HEAD_ROOT, &"11".repeat(32), 1))
}

fn answer(host: &mut Host, path: &str) -> Result<Vec<u8>, i32> {
    host.asked.push(path.to_string());
    let body = match path {
        p if p.ends_with(CHECKPOINT) => BOOTSTRAP,
        "/eth/v1/beacon/light_client/updates?start_period=1937&count=16" => UPDATES,
        "/eth/v1/beacon/light_client/finality_update" => &host.finality,
        _ => return Err(EIO),
    };
    Ok(body.as_bytes().to_vec())
}

fn head_of(hosts: &mut [Host], light: &mut Light) -> Result<light::Head, i32> {
    let n = hosts.len();
    light_head(light, &hex32(CHECKPOINT), n, &mut |i, p| answer(&mut hosts[i], p))
}

#[test]
fn checkpoint_walks_to_the_signed_head_and_its_state_root() {
    let head = head_of(&mut [host(FINALITY)], &mut None).unwrap();
    let want = (26_651_427, hex32(HEAD_ROOT), 1_797_526_955);
    assert_eq!((head.number, head.state_root, head.timestamp), want);
}

#[test]
fn second_read_keeps_the_store_and_asks_only_for_the_head() {
    let (mut hosts, mut light) = ([host(FINALITY)], None);
    head_of(&mut hosts, &mut light).unwrap();
    hosts[0].asked.clear();
    assert_eq!(head_of(&mut hosts, &mut light).unwrap().number, 26_651_427);
    assert_eq!(hosts[0].asked, ["/eth/v1/beacon/light_client/finality_update"]);
}

#[test]
fn changed_state_root_from_one_host_loses_to_the_honest_one() {
    let (mut hosts, mut light) = ([liar(), host(FINALITY)], None);
    assert_eq!(head_of(&mut hosts, &mut light).unwrap().state_root, hex32(HEAD_ROOT));
}

#[test]
fn changed_state_root_from_every_host_is_refused() {
    let (mut hosts, mut light) = ([liar()], None);
    assert_eq!(head_of(&mut hosts, &mut light).err(), Some(EPROTO));
}

// Signed one epoch apart; the older stays above the newer finalized slot.
#[test]
fn newer_of_two_signed_heads_wins_in_either_order() {
    for mut hosts in [[host(OLDER), host(NEWER)], [host(NEWER), host(OLDER)]] {
        assert_eq!(head_of(&mut hosts, &mut None).unwrap().number, 26_651_678);
    }
}

#[test]
fn host_with_no_updates_ends_in_an_error_not_a_loop() {
    let (mut host, mut light, mut asked) = (host(FINALITY), None, 0);
    let got = light_head(&mut light, &hex32(CHECKPOINT), 1, &mut |_, p| {
        asked += 1;
        match p.contains("/updates?") {
            true => Ok(b"[]".to_vec()),
            false => answer(&mut host, p),
        }
    });
    assert_eq!(got.err(), Some(EIO));
    assert!(asked < 5);
}
