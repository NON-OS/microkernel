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

//! The start of SimpleX walked through the real files, from the window's
//! first launch to the core it talks to: each name one side asks for is the
//! name the other side serves, admits or signs. A link proved elsewhere is
//! named where it is proved: the core's guest policy serves app.simplex on
//! 5225 (capsule_linux_proofs committed_policy_tests), its listing's key is
//! the kernel's SERVES key (market_proofs serves_key), setup's refusal is
//! answered EACCES and nothing installed (kernel_proofs install_stages,
//! setup_tests here), and a reply needs no peer entry (reply_to.rs takes
//! only a call owed to the server).

const LAUNCH: &str = include_str!("../../capsule_simplex_ui/src/serve/launch.rs");
const PIPE: &str = include_str!("../../capsule_simplex_ui/src/serve/pipe.rs");
const BOXCALL: &str = include_str!("../../capsule_simplex_ui/src/serve/boxcall.rs");
const SERVES: &str = include_str!("../../../src/services/registry/serves.rs");
const SERVE_RULE: &str = include_str!("../../../src/services/registry/serve_rule.rs");
const WIRE: &str = include_str!("../../nonos_serve_wire/src/ops.rs");
const CATALOGUE: &str = include_str!("../../../tools/nix/capsules.json");
const INDEX: &str = include_str!("../../../nonos-data/market/index.json");
const MK: &str = include_str!("../../capsule_simplex_ui/Capsule.mk");

/// The text between `after` and the next `until` past it in `text`.
fn between<'a>(text: &'a str, after: &str, until: &str) -> &'a str {
    let at = text.find(after).unwrap_or_else(|| panic!("{after}")) + after.len();
    let end = text[at..].find(until).unwrap_or_else(|| panic!("{until} after {after}"));
    &text[at..at + end]
}

/// The core's listing, as the window launches it.
fn core() -> &'static str {
    between(LAUNCH, "const CORE: &[u8] = b\"", "\"")
}

/// The record of `field` in the JSON object that names `key`.
fn field_after<'a>(json: &'a str, key: &str, field: &str) -> &'a str {
    let at = json.find(key).unwrap_or_else(|| panic!("{key}"));
    between(&json[at..], &format!("\"{field}\": \""), "\"")
}

#[test]
fn the_window_launches_the_listing_the_kernel_pairs_with_it() {
    let paired = between(SERVES, "pub(crate) const LISTINGS: &[(&str, &str)] = &[", "];");
    assert!(paired.contains(&format!("(\"app.simplex\", \"{}\")", core())), "{paired}");
}

#[test]
fn the_window_owns_the_name_it_is_paired_by() {
    // admit_launch answers Served only to a caller that owns app.simplex.
    let endpoint = field_after(CATALOGUE, "\"handle\": \"app.simplex\"", "service_endpoint");
    assert!(endpoint.ends_with(":app.simplex"), "{endpoint}");
}

#[test]
fn the_window_calls_the_name_the_run_role_is_served_at_and_may_look_it_up() {
    let kernel = between(SERVE_RULE, "SERVE_PREFIX: &str = \"", "\"");
    let wire = between(WIRE, "ENDPOINT_PREFIX: &str = \"", "\"");
    assert_eq!(kernel, wire);
    let served = format!("{kernel}app.simplex");
    for side in [PIPE, BOXCALL] {
        assert_eq!(between(side, "const SERVICE: &[u8] = b\"", "\""), served);
    }
    let peers = between(MK, "CAPSULE_IPC_PEERS        :=", "\n");
    assert!(peers.split_whitespace().any(|p| p == served), "the exact name: {peers}");
    let signed = field_after(CATALOGUE, "\"handle\": \"app.simplex\"", "ipc_peers");
    assert!(signed.split_whitespace().any(|p| p == served), "the catalogue: {signed}");
}

#[test]
fn the_core_is_a_signed_release_fetched_from_the_mirror_not_a_test_host() {
    let entry = format!("\"listing_id\": \"{}\"", core());
    let signature = field_after(INDEX, &entry, "publisher_signature");
    assert_eq!(signature.len(), 128, "an ed25519 signature in hex");
    assert!(signature.bytes().all(|b| b.is_ascii_hexdigit()));
    let url = field_after(INDEX, &entry, "package_url");
    assert!(url.starts_with("http://mirror.nonos.software"), "{url}");
    let at = INDEX.find(&entry).unwrap();
    let release = &INDEX[at..at + INDEX[at..].find("\"validation\"").unwrap()];
    assert!(release.contains("\"x86_64-linux\""), "runs here");
    assert!(release.contains("\"ForeignExec\""), "run by the Linux role");
}
