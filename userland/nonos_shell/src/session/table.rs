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

//! The commands a session answers to, each a shared builtin (`nslookup` and
//! `ping` ask the host, which answers them only on the Direct route), and
//! the few that belong to the session itself: `true`, `false`, `exit`,
//! `help`, `set`, `unset` and `env` over the variables of the session, `alias`,
//! `unalias` and `type` (also `which`), `whoami`, `history`, `clear`, and
//! `NAME=VALUE`.

use super::help::help;
use super::history::history;
use super::names::{alias, kind, unalias};
use super::release::version;
use super::who::{role_allows, whoami};
use super::Session;
use crate::builtin::{
    attest, b64, clock, diff, dns, echo, ed25519, hash, hex, mem, path, ping, printf, prove, ps,
    rand, seq, service, test, verify,
};
use crate::host::Host;
use crate::out::ShellOut;
pub use own::CLEAR;
use own::{assign, clear, exit};
use vars::{env, read, set, unset};

mod own;
mod vars;

pub(super) enum Done {
    Status(i32),
    Exit(i32),
}

/// Every name this shell runs, as `help` lists them.
pub const NAMES: &[&[u8]] = &[
    b"alias",
    b"attest",
    b"b64",
    b"basename",
    b"clear",
    b"commands",
    b"date",
    b"diff",
    b"dirname",
    b"echo",
    b"ed25519",
    b"env",
    b"exit",
    b"false",
    b"hash",
    b"help",
    b"hex",
    b"history",
    b"man",
    b"mem",
    b"nslookup",
    b"pcr",
    b"ping",
    b"printf",
    b"prove",
    b"ps",
    b"rand",
    b"read",
    b"seq",
    b"service",
    b"set",
    b"svc",
    b"test",
    b"true",
    b"type",
    b"unalias",
    b"unset",
    b"uptime",
    b"verify",
    b"version",
    b"which",
    b"whoami",
];

pub(super) fn call(
    s: &mut Session,
    out: &mut dyn ShellOut,
    host: &mut dyn Host,
    w: &[&[u8]],
) -> Done {
    let Some(name) = w.first() else { return Done::Status(0) };
    if !role_allows(s.who.as_ref(), name, out) {
        return Done::Status(1);
    }
    let ok = match *name {
        b"echo" => {
            echo::run(out, w);
            true
        }
        b"printf" => printf::run(out, w),
        b"seq" => seq::run(out, w),
        b"hex" => hex::run(out, w),
        b"b64" => b64::run(out, w),
        b"hash" => hash::run(out, w),
        b"rand" => rand::run(out, host, w),
        b"basename" => path::basename(out, w),
        b"dirname" => path::dirname(out, w),
        b"diff" => diff::run(out, host, w),
        b"date" => clock::date(out, host),
        b"uptime" => clock::uptime(out, host),
        b"mem" => mem::run(out, host),
        b"attest" => attest::run(out, host),
        b"pcr" => attest::pcr(out, host),
        b"ps" => ps::run(out, host, w),
        b"service" | b"svc" => service::run(out, host, w),
        b"nslookup" => dns::nslookup(out, host, w),
        b"ping" => ping::run(out, host, w),
        b"ed25519" => ed25519::run(out, host, w),
        b"prove" => return Done::Status(prove::prove(out, host, w)),
        b"verify" => return Done::Status(verify::verify(out, host, w)),
        b"true" => true,
        b"false" => false,
        b"test" => return Done::Status(test::run(out, w)),
        b"exit" => return exit(out, w),
        b"help" | b"commands" | b"man" => help(out, w),
        b"version" => version(out, w),
        b"env" => env(s, out),
        b"set" => set(s, out, w),
        b"unset" => unset(s, out, w),
        b"read" => read(s, out, host, w),
        b"alias" => alias(s, out, w),
        b"unalias" => unalias(s, out, w),
        b"type" | b"which" => kind(s, out, w),
        b"whoami" => whoami(s.who.as_ref(), out),
        b"history" => history(s, out, w),
        b"clear" => clear(out),
        other => return assign(s, out, other, w.len()),
    };
    Done::Status(i32::from(!ok))
}
