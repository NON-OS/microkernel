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
//! Naming the machine's audio when it cannot play.
//! How each Notify the AML queued is routed (server/notify.rs), read from
//! the shipping source as the power-only build's gate sites are: every
//! subsystem that serves an object is offered it, in one chain that stops
//! at the first to take it, and a Notify none takes is logged and no
//! other. The device power and hot-plug gates are held in `release`.

const NOTIFY: &str = include_str!("../../capsule_acpi/src/server/notify.rs");

/// The source with its whitespace taken out.
fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Every subsystem's call, in the order the chain offers the Notify.
const CHAIN: [&str; 8] = [
    "crate::power::notified(power,aml,host,id,value)",
    "crate::buttons::notified(buttons,aml,host,id,value)",
    "crate::cooling::notified(cooling,aml,host,id,value)",
    "crate::cpu::notified(cpus,aml,host,id,value)",
    "crate::backlight::notified(backlight,aml,id,value)",
    "crate::hotkeys::notified(hotkeys,aml,host,id,value)",
    "crate::apei::notified(apei,id)",
    "crate::typec::notified(typec,aml,host,id)",
];

#[test]
fn every_subsystem_is_offered_each_notify_in_one_chain() {
    let src = flat(NOTIFY);
    let chain = format!("letserved={};", CHAIN.join("||"));
    assert!(src.contains(&chain), "a subsystem left out of the chain, or the chain broken");
    assert!(src.contains("whileletSome((id,value))=acpi.aml.rt.notifications.pop_front()"));
}

#[test]
fn only_a_notify_no_one_takes_is_logged() {
    let src = flat(NOTIFY);
    let unserved = "if!served&&!(on(Part::Hotplug)&&crate::hotplug::notified(acpi,id,value)){";
    let at = src.find(unserved).expect("the log is not behind the served test");
    let log = src.find("Line::new(b\"notify\")").expect("an unserved Notify is not logged");
    assert!(log > at, "the log stands before the test");
    assert_eq!(src.matches("Line::new(").count(), 1, "something else is logged");
}
