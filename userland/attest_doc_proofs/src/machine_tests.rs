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

//! The facts about the machine now: route, device memory, the store and who
//! holds authority.

use nonos_route_proof::{Network, RouteReport, RouteVerdict, Stage, Stale};

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::signed::{Checked, Signed, LAPSES_MS};
use crate::proofs::judge::state::State::*;
use crate::proofs::judge::step::{Item, Step};
use crate::proofs::words::why;

fn route(route: RouteVerdict) -> Step {
    line(&Facts { route, ..good() }, &signed(), Item::Route)
}

#[test]
fn a_route_is_proven_only_while_its_transport_says_so() {
    assert_eq!(route(RouteVerdict::Anonymous(Network::Tor)).result, "Tor");
    let up = route(RouteVerdict::Anonymous(Network::Nym));
    assert_eq!((up.state, up.word), (Proven, "Route checked"), "not that the traffic is safe");
    let open = route(RouteVerdict::Exposed);
    assert_eq!((open.state, open.word), (Failed, "Not private"));
    assert_eq!(route(RouteVerdict::Unknown).state, Unread);
    let down = route(RouteVerdict::NotEstablished(Network::Tor, Stale::Old));
    assert_eq!((down.state, down.word), (NotChecked, "Not up"));
    assert!(down.reason.contains(why(Stale::Old)));
    // The route line covers the default route only, so it claims nothing
    // about other ways out.
    assert!(!down.reason.contains("another way"), "{}", down.reason);
}

#[test]
fn a_transport_that_is_not_proven_cannot_vouch_for_the_route() {
    for authority in [None, Some(255), Some(3)] {
        let list = programs(&[CLEAN[1], P(3, "net.anon", 0x1D, authority)]);
        let f = Facts { programs: Some(list), ..good() };
        assert_eq!(line(&f, &signed(), Item::Route).state, NotCovered, "{authority:?}");
    }
    let gone = Facts { programs: Some(programs(&CLEAN[..2])), ..good() };
    assert_eq!(line(&gone, &signed(), Item::Route).state, NotCovered);
}

#[test]
fn the_report_is_shown_with_its_numbers() {
    let report = RouteReport {
        network: Network::Tor,
        stage: Stage::Ready,
        signatures_verified: 6,
        signatures_required: 5,
        nodes: u32::MAX,
        valid_for_ms: 1,
        routes_open: 2,
        hops_authenticated: 2,
        hops: 3,
        surbs: 0,
        cover_traffic: false,
        reason: 0,
    };
    let s = line(&Facts { report: Some(report), ..good() }, &signed(), Item::Route);
    let said: Vec<&str> = s.values.iter().map(|v| v.text.as_str()).collect();
    assert_eq!(said, ["6 checked, 5 needed", "4294967295", "2 of 3"]);
    // The mixes of Nym report nothing about themselves, so none is claimed.
    let nym = Some(RouteReport { network: Network::Nym, ..report });
    let nym = Facts { report: nym, route: RouteVerdict::Anonymous(Network::Nym), ..good() };
    let s = line(&nym, &signed(), Item::Route);
    assert_eq!(s.values.len(), 2);
    assert!(!s.reason.contains("every hop"));
    assert!(s.reason.ends_with("The mixes are taken from the signed directory."));
}

#[test]
fn every_reason_a_route_is_down_has_its_own_words() {
    let all = [
        Stale::NoReport,
        Stale::Old,
        Stale::Stage(Stage::Cold),
        Stale::DirectoryUnsigned,
        Stale::DirectoryExpired,
        Stale::NoOpenRoute,
        Stale::HopUnauthenticated,
    ];
    let words: std::collections::BTreeSet<&str> = all.into_iter().map(why).collect();
    assert_eq!(words.len(), all.len());
}

#[test]
fn device_memory_is_confined_only_at_the_time_a_current_document_binds() {
    let memory = |f: &Facts, s: &Signed| line(f, s, Item::Memory);
    let held = memory(&good(), &signed());
    assert_eq!((held.state, held.word), (Proven, "Confined"));
    assert!(held.reason.contains("when signed at 10:00:00."), "{}", held.reason);
    let other = with_doc(Checked { registry: [1; 32], ..checked() });
    let old = Facts { now_ms: Some(NOW + LAPSES_MS), ..good() };
    for (f, s) in [(good(), Signed::Refused), (good(), other), (old, signed())] {
        let s = memory(&f, &s);
        assert_eq!((s.state, s.word), (Stated, "Not confirmed"), "the kernel only says so");
    }
    assert_eq!(memory(&Facts { dma: None, ..good() }, &signed()).state, Unread);
}

#[test]
fn open_device_memory_stays_open_and_a_shared_group_is_not_confined() {
    let memory = |f: &Facts, s: &Signed| line(f, s, Item::Memory);
    let open = Checked { dma_held: false, unconfined: 2, ..checked() };
    let stale = Checked { registry: [1; 32], ..open.clone() };
    let flagged = Facts { dma: Some(Dma::Open), ..good() };
    let cases = [
        (good(), with_doc(open)),
        (good(), with_doc(stale)),
        (flagged.clone(), signed()),
        (flagged, Signed::Refused),
    ];
    for (f, s) in cases {
        let s = memory(&f, &s);
        assert_eq!((s.state, s.word), (Failed, "Open"));
        assert!(s.reason.starts_with("Device DMA not confined by hardware."));
    }
    let shared = Facts { dma: Some(Dma::Shared), ..good() };
    for s in [signed(), Signed::Refused] {
        let s = memory(&shared, &s);
        assert_eq!((s.state, s.word), (NotCovered, "Shared"));
    }
}

#[test]
fn the_store_is_told_and_silence_is_not_nothing_kept() {
    let kept = |keeps| line(&Facts { keeps, ..good() }, &signed(), Item::Kept);
    assert_eq!((kept(Some(true)).state, kept(Some(true)).word), (Stated, "Kept"));
    assert_eq!((kept(Some(false)).state, kept(Some(false)).word), (Stated, "Nothing kept"));
    assert_eq!((kept(None).state, kept(None).word), (Unread, "Not readable"));
}

#[test]
fn authority_holds_only_when_every_rule_is_settled_and_holds() {
    let with = |third: Option<bool>| {
        let mut f = good();
        let live = f.live.as_mut().unwrap();
        live[2] = Live { holds: third, found: 3, broken: "The third is broken.", ..live[2] };
        line(&f, &signed(), Item::Authority)
    };
    assert_eq!((with(Some(true)).state, with(Some(true)).word), (Proven, "Holds"));
    let broken = with(Some(false));
    assert_eq!((broken.state, broken.result.as_str()), (Failed, "3 of 4 rules"));
    assert_eq!(broken.values[2].text, "broken by 3");
    assert_eq!(broken.reason, "The third is broken.", "the reason of that rule and no other");
    assert_eq!(with(None).state, Unread);
    for live in [None, Some(Vec::new())] {
        assert_eq!(line(&Facts { live, ..good() }, &signed(), Item::Authority).state, Unread);
    }
}

#[test]
fn the_trust_screen_warns_on_either_sign_of_open_memory() {
    use crate::dma_words::{boot_warning, reach};
    let reached = [(false, false), (false, true), (true, false), (true, true)];
    let reached = reached.map(|(open, shared)| reach(open, shared));
    assert_eq!(reached, [Dma::Held, Dma::Shared, Dma::Open, Dma::Open]);
    assert_eq!(boot_warning(false, false), None);
    assert_eq!(boot_warning(true, true), Some(&b"No DMA protection: dma-allowlist"[..]));
    assert_eq!(boot_warning(true, false), Some(&b"No DMA protection"[..]));
    assert_eq!(boot_warning(false, true), Some(&b"No DMA protection"[..]));
}
