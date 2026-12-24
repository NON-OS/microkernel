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
//! What net.core's resolver never says: a .onion name to any server, and a

//! net.core asks a DNS server only for a name an app asked it for: a query
//! starts in one place, for a lookup that only an app's OP_RESOLVE_A makes,
//! and the loop's sweep asks again only for lookups already waiting. No
//! name is asked at boot, on a new lease or to find out what the network
//! reaches.

const NET_CORE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_net_core/src");

fn sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let code: String = std::fs::read_to_string(&p)
                .unwrap()
                .lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            out.push((p.display().to_string(), code));
        }
    }
}

/// The files of net.core whose code contains `needle`.
fn holding(all: &[(String, String)], needle: &str) -> Vec<String> {
    let mut found: Vec<String> = all
        .iter()
        .filter(|(_, s)| s.contains(needle))
        .map(|(p, _)| p.rsplit("/src/").next().unwrap_or(p).to_string())
        .collect();
    found.sort();
    found
}

#[test]
fn a_dns_query_is_sent_only_for_a_name_an_app_asked() {
    let mut all = Vec::new();
    sources(std::path::Path::new(NET_CORE), &mut all);
    assert_eq!(holding(&all, "start_query("), ["server/handlers/dns/asks.rs"], "one place sends");
    assert_eq!(holding(&all, "PENDING.lock().add("), ["server/handlers/dns/resolve_a.rs"]);
    assert_eq!(
        holding(&all, "resolve_a::handle("),
        ["server/handlers/dns/dispatch.rs"],
        "a lookup is made only for a request"
    );
    let dispatch = &all.iter().find(|(p, _)| p.ends_with("dns/dispatch.rs")).unwrap().1;
    assert!(dispatch.contains("OP_RESOLVE_A => resolve_a::handle(sender_pid, req, body, tx)"));
    // The sweep asks again for what waits, and makes no lookup of its own.
    let settle = &all.iter().find(|(p, _)| p.ends_with("dns/settle.rs")).unwrap().1;
    assert!(settle.contains("PENDING.lock().sweep(") && !settle.contains("Lookup {"));
    assert_eq!(
        holding(&all, "Lookup {"),
        ["server/handlers/dns/lookups.rs", "server/handlers/dns/resolve_a.rs"],
        "the type, and the one request that fills one"
    );
}
