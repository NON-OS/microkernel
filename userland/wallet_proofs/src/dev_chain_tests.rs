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

//! Local dev chain (chain 31337, P5): in the network table only with the
//! `dev-chain` feature, which only the development capsule set turns on.
//! Without it, as every release builds, the table holds mainnet and Sepolia
//! alone. With it, the network holds one RPC name and no address: route link
//! dials that name at the address the boot lane forwards
//! (tools/nonos_qemu/dev_chain.py), and no screen string names either.

use std::path::{Path, PathBuf};

use crate::wallet::chain::{current, named, pick, pick_at, COUNT, NETWORKS};

/* What a screen could print of where the dev chain node is: none of these is
 * ever a string in the wallet. */
const ENDPOINT_PARTS: [&str; 6] =
    ["10.0.2.", "127.0.0.1", "localhost", ":8545", "http://", "rpc.devnet"];

#[cfg(not(feature = "dev-chain"))]
#[test]
fn a_release_build_has_no_chain_31337() {
    let ids: Vec<u64> = NETWORKS.iter().map(|n| n.id).collect();
    assert_eq!(ids, [1, 11_155_111], "mainnet and Sepolia, and nothing else");
    assert_eq!(COUNT, 2);
    assert!(NETWORKS.iter().all(|n| n.id != 31_337 && n.name != "Local dev chain"));
    assert_eq!(named(31_337), "an unknown network");
    let _held = super::fetch_tests::hold();
    pick(false);
    assert!(!pick_at(2), "no network sits past Sepolia");
    assert_eq!(current().id, 1);
}

#[cfg(feature = "dev-chain")]
mod with_the_feature {
    use super::*;
    use crate::pick::Route;
    use crate::wallet::chain::{host_shown, rpc_host, LOCAL};
    use crate::wallet::net::devnet::{dial_at, DEVNET_RPC_AT, DEVNET_RPC_HOST};
    use crate::wallet::net::private_route::refused;
    use crate::wallet::net::route_text::{route_part, route_value};
    use crate::wallet::net::wallet_route::WalletRoute;

    #[test]
    fn the_network_is_chain_31337_named_local_dev_chain() {
        assert_eq!(COUNT, 3);
        assert_eq!(NETWORKS[2].id, 31_337);
        assert_eq!(NETWORKS[2].name, "Local dev chain");
        assert_eq!(LOCAL.id, nonos_nox_config::DEVNET);
        assert_eq!(named(31_337), "Local dev chain");
        const { assert!(!LOCAL.shield, "the NOX Shield of Sepolia is not on the devnet") };
        assert_eq!(
            Ok(LOCAL.nox),
            nonos_nox_config::address(31_337, nonos_nox_config::Contract::NoxToken)
        );
        assert_eq!(LOCAL.explorer, "");
    }

    /* The network holds a TLS name, never an address or a port: where that
     * name goes is the boot lane address route link dials. */
    #[test]
    fn the_endpoint_is_the_boot_lane_address_not_a_wallet_constant() {
        assert_eq!(LOCAL.rpcs, [DEVNET_RPC_HOST]);
        for host in LOCAL.rpcs {
            assert!(!host.contains(':') && !host.contains('/'), "{host}: a name alone");
            let digits = host.bytes().all(|b| b.is_ascii_digit() || b == b'.');
            assert!(!digits, "{host}: not an address");
            assert_eq!(dial_at(host), DEVNET_RPC_AT, "dialled at the lane address");
        }
        assert!(DEVNET_RPC_AT.starts_with("10.0.2."), "on QEMU user network");
        assert_ne!(DEVNET_RPC_AT, "10.0.2.2", "not the slirp host, which QEMU cannot forward");
        /* No public network shares the name. */
        for n in &NETWORKS[..2] {
            assert!(!n.rpcs.contains(&DEVNET_RPC_HOST), "{}", n.name);
        }
    }

    #[test]
    fn picking_it_reads_from_its_name_over_the_local_route() {
        let _held = super::super::fetch_tests::hold();
        pick_at(2);
        assert_eq!(current().id, 31_337);
        assert_eq!(rpc_host(), DEVNET_RPC_HOST);
        assert_eq!(host_shown(rpc_host()), "Local dev chain");
        assert!(!pick_at(3), "no network sits past Local dev chain");
        assert_eq!(current().id, 31_337);
        pick(false);
        assert_eq!(current().id, 1);
        assert_eq!(host_shown(rpc_host()), rpc_host(), "a public host is shown as it is");
    }

    /* Local is the one route that is not Nym or Tor, and route link never
     * hands the wallet one: only the network itself picks it. */
    #[test]
    fn the_local_route_is_direct_and_never_taken_from_route_link() {
        assert_eq!(WalletRoute::Local.link(), Some(Route::Direct));
        assert_eq!(refused(WalletRoute::Local), None);
        assert!(WalletRoute::Local.patience_ms() > 0);
        for r in [Route::Direct, Route::Nym(7), Route::Anon(9), Route::Down("x")] {
            assert_ne!(WalletRoute::from_link(r), WalletRoute::Local, "{r:?}");
        }
    }

    #[test]
    fn no_screen_string_of_the_network_names_its_endpoint() {
        let shown = [
            LOCAL.name,
            LOCAL.connected,
            LOCAL.explorer,
            host_shown(LOCAL.rpcs[0]),
            route_value(Some(WalletRoute::Local)),
            route_part(Some(WalletRoute::Local)).unwrap_or(""),
        ];
        for text in shown {
            assert!(!text.contains(DEVNET_RPC_HOST), "{text:?} names the RPC host");
            assert!(!text.contains(DEVNET_RPC_AT), "{text:?} names the address");
            for part in ENDPOINT_PARTS {
                assert!(!text.contains(part), "{text:?} holds {part}");
            }
        }
    }
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("the wallet source") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/* No string in the wallet source names where a node is: the dev chain
 * endpoint lives in route link and the boot lane alone, whatever the build. */
#[test]
fn no_wallet_string_holds_an_endpoint() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_wallet_nonos/src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    assert!(files.len() > 100, "the wallet source is there");
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a source file");
        for (n, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") || code.starts_with('*') || code.starts_with("/*") {
                continue;
            }
            for part in ENDPOINT_PARTS {
                assert!(!line.contains(part), "{}:{}: holds {part}", file.display(), n + 1);
            }
        }
    }
}
