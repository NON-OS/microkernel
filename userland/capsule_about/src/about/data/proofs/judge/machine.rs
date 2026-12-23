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

//! What the kernel can settle about privacy and authority on this machine.

use alloc::format;
use alloc::string::{String, ToString};

use nonos_route_proof::{Network, RouteVerdict};

use super::super::words::{network, why};
use super::facts::{Dma, Facts};
use super::programs::Row;
use super::signed::{Checked, Signed};
use super::state::State::{Failed, NotChecked, NotCovered, Proven, Stated, Unread};
use super::step::{Item, Step};

/// The transport reports about itself, so its word counts as proven only
/// when the transport is: `programs` are the judged lines of the list.
pub fn route(f: &Facts, programs: &[Row]) -> Step {
    let step = route_of(f);
    let RouteVerdict::Anonymous(n) = f.route else { return step };
    let carrier = match n {
        Network::Nym => "net.nym",
        Network::Tor => "net.anon",
    };
    if programs.iter().any(|r| r.name == carrier && r.state == Proven) {
        return step;
    }
    let why = "The transport says it is up, and the transport itself is not a proven program of \
               this release.";
    Step { state: NotCovered, word: NotCovered.word(), reason: why.into(), ..step }
}

fn route_of(f: &Facts) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Route, state, result, why);
    match f.route {
        RouteVerdict::Anonymous(n) => {
            let text = match n {
                Network::Tor => {
                    "Within the last thirty seconds Tor reported a signed directory, an open \
                     route, and that every hop on it proved who it is."
                }
                Network::Nym => {
                    "Within the last thirty seconds the Nym mixnet reported an open route. The \
                     gateway proved who it is. The mixes are taken from the signed directory."
                }
            };
            // The route alone: what goes over it is not settled here.
            reported(f, step(Proven, network(n), text).worded("Route checked"))
        }
        RouteVerdict::Exposed => step(
            Failed,
            "direct",
            "Traffic leaves on the direct route. Every site sees the address of this machine.",
        )
        .worded("Not private"),
        RouteVerdict::NotEstablished(n, s) => {
            let text =
                format!("Set to {}, and {}. Nothing leaves by another way.", named(n), why(s));
            reported(f, step(NotChecked, network(n), &text).worded("Not up"))
        }
        RouteVerdict::Unknown => step(Unread, "", "The chosen route could not be read."),
    }
}

fn named(n: Network) -> &'static str {
    match n {
        Network::Nym => "the Nym mixnet",
        Network::Tor => "Tor",
    }
}

fn reported(f: &Facts, step: Step) -> Step {
    let Some(r) = &f.report else { return step };
    let signed = format!("{} checked, {} needed", r.signatures_verified, r.signatures_required);
    let step = step
        .value("Directory signatures", signed)
        .value("Relays in the directory", r.nodes.to_string());
    // The mixes of Nym prove nothing about themselves, so no count of hops
    // is given for them.
    match r.network {
        Network::Tor => step.value(
            "Hops that proved themselves",
            format!("{} of {}", r.hops_authenticated, r.hops),
        ),
        Network::Nym => step,
    }
}

/// The fixed words for a machine whose devices are not held (the boot
/// splash shows them too), and what they mean.
const OPEN: &str = "Device DMA not confined by hardware. A device can reach memory it was \
                    not given.";

const SHARED: &str =
    "Two devices share a group in the hardware. Each keeps to its own memory, and \
                      what they send to each other is not checked.";

/// Whether a device can reach memory it was not given. The boot flags are
/// the word of the kernel; the document binds the same facts under the TPM,
/// at the time it was signed.
pub fn memory(f: &Facts, signed: &Signed, kernel_proven: bool) -> Step {
    memory_of(f, signed).backed(kernel_proven)
}

fn memory_of(f: &Facts, signed: &Signed) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Memory, state, result, why);
    let flags = "kernel record";
    // A document that says open stands, however old: nothing took it back.
    if let Signed::Checked(c) = signed {
        if !c.dma_held {
            return bound(step(Failed, c.unit.unwrap_or("no unit"), OPEN).worded("Open"), c);
        }
    }
    match (f.dma, signed) {
        (Some(Dma::Open), _) => step(Failed, flags, OPEN).worded("Open"),
        (Some(Dma::Shared), _) => step(NotCovered, flags, SHARED).worded("Shared"),
        (Some(Dma::Held), Signed::Checked(c)) if signed.current(f.registry, f.now_ms) => {
            let why = format!(
                "A unit kept every device to the memory it was given when signed at {}. The \
                 document of the TPM binds it.",
                c.asked
            );
            bound(step(Proven, c.unit.unwrap_or("no unit"), &why).worded("Confined"), c)
        }
        (Some(Dma::Held), _) => {
            let why = "The kernel says it keeps every device to its own memory. No current \
                       document of the TPM confirms it.";
            step(Stated, flags, why).worded("Not confirmed")
        }
        (None, _) => step(Unread, "", "The kernel did not answer, so nothing is claimed."),
    }
}

/// The values the document binds.
fn bound(step: Step, c: &Checked) -> Step {
    step.value("Unit", c.unit.unwrap_or("no unit").to_string())
        .value("Mappings around it", c.unconfined.to_string())
        .value("Devices with full reach", c.open_devices.to_string())
        .value("Signed at", c.asked.clone())
}

pub fn kept(f: &Facts) -> Step {
    let (word, result, why) = match f.keeps {
        Some(true) => (
            "Kept",
            "store on disk",
            "This boot keeps what is written to the store, encrypted, until it is erased.",
        ),
        Some(false) => (
            "Nothing kept",
            "memory only",
            "This boot keeps what is written in memory alone. It is gone at power off.",
        ),
        None => {
            let why = "The kernel did not answer, so nothing is claimed.";
            return Step::new(Item::Kept, Unread, "", why);
        }
    };
    Step::new(Item::Kept, Stated, result, why).worded(word)
}

pub fn authority(f: &Facts, kernel_proven: bool) -> Step {
    authority_of(f).backed(kernel_proven)
}

fn authority_of(f: &Facts) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Authority, state, result, why);
    let Some(live) = f.live.as_ref().filter(|l| !l.is_empty()) else {
        return step(Unread, "", "The process table could not be read.");
    };
    let held = live.iter().filter(|c| c.holds == Some(true)).count();
    let result = format!("{held} of {} rules", live.len());
    let (state, why) = if let Some(c) = live.iter().find(|c| c.holds == Some(false)) {
        (Failed, c.broken)
    } else if held < live.len() {
        (Unread, "Not every check could be settled.")
    } else {
        (Proven, "Read from the process table now, and every rule below holds.")
    };
    let word = if state == Proven { "Holds" } else { state.word() };
    live.iter().fold(step(state, &result, why).worded(word), |s, c| {
        s.value(c.claim, settled(c.holds, c.found))
    })
}

fn settled(holds: Option<bool>, found: u32) -> String {
    match holds {
        Some(true) => String::from("holds"),
        Some(false) => format!("broken by {found}"),
        None => String::from("not settled"),
    }
}
