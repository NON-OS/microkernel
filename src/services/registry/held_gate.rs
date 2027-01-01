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

//! The gate a send passes: the list an endpoint is held to (held.rs says
//! why), or the capsule the kernel held it to at run time.
//!
//! A Linux run's served endpoint carries the listener of a guest that serves
//! one capsule (SERVE_ONE, serve_rule.rs), so the kernel holds it to that
//! capsule: only the process owning the capsule's endpoint reaches it, by
//! name, port or pid, and no other capsule, run or peer does. A list comes
//! first, so a hold never opens a held driver; an endpoint neither listed nor
//! held is reached as it always was.

use super::callers_of;

/// Who asks a run to save what it keeps (nonos_serve_wire::save).
const SAVER: &str = "desktop_shell";

/// Whether a caller may send to `endpoint`, held at run time to `held_to`,
/// given `owns`, which says whether the caller owns an endpoint of that name.
pub(crate) fn endpoint_admits(
    endpoint: &str,
    held_to: Option<&str>,
    owns: impl Fn(&str) -> bool,
) -> bool {
    match callers_of(endpoint) {
        Some(callers) => callers.iter().any(|c| owns(c)),
        None => held_to.is_none_or(owns),
    }
}

/// Whether a caller may write straight into the inbox of a process serving
/// the endpoints `served`, each with its requirement and its run-time hold.
/// `caps` says whether the caller passes an endpoint's capability gate,
/// given its name and requirement: the rule a send by name applies
/// (registry/policy.rs caps_admit), so a send by pid admits no caller a send
/// by name would refuse, and refuses none it would admit.
///
/// The desktop shell passes a run-time hold here, and only here: it asks the
/// run to save what it keeps before a lock and before Power Off, which the
/// hold refused. By the served name it is refused as anyone is, and the run
/// answers it that one request alone (capsule_linux serve_one/pump.rs).
///
/// Every endpoint a process serves is read from that one inbox, so a send by
/// pid is a send to each of them and must pass each one's gate: its
/// capabilities, its list and its hold. Before this, MkIpcSendToPid checked
/// none, and a capsule without Network reached net.sockets, or a card's
/// driver, by looking up its pid.
pub(crate) fn inbox_admits<'a>(
    served: impl IntoIterator<Item = (&'a str, u64, Option<&'a str>)>,
    caps: impl Fn(&str, u64) -> bool,
    owns: impl Fn(&str) -> bool,
) -> bool {
    served.into_iter().all(|(name, required, held_to)| {
        let saves = held_to.is_some() && callers_of(name).is_none() && owns(SAVER);
        caps(name, required) && (endpoint_admits(name, held_to, &owns) || saves)
    })
}
