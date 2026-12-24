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

//! What a builtin may ask of the machine it runs on, beyond writing lines:
//! randomness, the clocks, memory figures, the process table, the service
//! registry, reading and writing a file, a proof of the machine and the
//! check of a bundle, and on the Direct route a name lookup and an ICMP
//! echo. The GUI terminal answers from the kernel under its own
//! capabilities; a headless session answers from whatever its capsule holds. Every answer may be
//! None: a builtin whose host cannot answer says so and fails, it never
//! guesses.

use crate::glob::Listed;
use alloc::vec::Vec;

mod facts;
mod net;
mod prove;
pub use facts::{Attest, Mem, Proc, Service, PROOF_PATH_ONLY, PROOF_STARK};
pub use net::{Echo, Resolve};
pub use prove::{Proved, Standing, Statement, Verified, NEEDS_TERMINAL};

pub trait Host {
    /// Fill `buf` from the generator of the kernel; false if it would not.
    fn random(&mut self, buf: &mut [u8]) -> bool;
    /// Milliseconds since the Unix epoch, if the machine has a wall clock.
    fn wall_ms(&mut self) -> Option<u64>;
    /// Milliseconds since boot.
    fn uptime_ms(&mut self) -> Option<u64>;
    /// The memory of the machine, if the host may read it.
    fn mem(&mut self) -> Option<Mem>;
    /// The processes of the machine, if the host may read the table.
    fn procs(&mut self) -> Option<Vec<Proc>>;
    /// The bytes of a file, read whole and held to `max`; None if it cannot be
    /// read or is longer.
    fn read_file(&mut self, path: &[u8], max: usize) -> Option<Vec<u8>>;
    /// The next line of the standard input of the program, its newline left
    /// out; None at its end, or for a host that has none (`read`).
    fn read_line(&mut self) -> Option<Vec<u8>> {
        None
    }
    /// The measured state of this boot, if the kernel recorded one. A host that
    /// cannot read it keeps the default and `attest` says so.
    fn attest(&mut self) -> Option<Attest> {
        None
    }
    /// Look `name` up in the service registry of the kernel. `name` is already
    /// held to `builtin::service::NAME_MAX` bytes of printable ASCII. A host
    /// that cannot ask keeps the default and `service` says so.
    fn service(&mut self, _name: &[u8]) -> Service {
        Service::Unanswered
    }
    /// The IPv4 address `host` names, asked of the resolver of the machine. Only
    /// on the Direct route: a lookup leaves in the clear.
    fn resolve(&mut self, _host: &[u8]) -> Resolve {
        Resolve::Unavailable
    }
    /// One ICMP echo to `dst`, numbered `seq`, waited for a bounded time.
    /// Only on the Direct route: ICMP crosses no anonymity network.
    fn echo(&mut self, _dst: [u8; 4], _seq: u16) -> Echo {
        Echo::Unavailable
    }
    /// Prove this machine to a verifier that chose `nonce` (None: the host
    /// draws one), calling `step` with each step and its milliseconds as it
    /// ends, so the person sees it run. A host that cannot keeps the
    /// default: `prove` then says so and could not check.
    fn prove(&mut self, _nonce: Option<[u8; 32]>, _step: &mut dyn FnMut(&[u8], u64)) -> Proved {
        Proved::Refused(NEEDS_TERMINAL.into())
    }
    /// Check each statement a bundle holds, on this machine.
    fn verify_bundle(&mut self, _bundle: &[u8]) -> Verified {
        Verified::Unchecked(NEEDS_TERMINAL.into())
    }
    /// Write `bytes` to `path` whole, replacing what was there; false if
    /// it could not.
    fn write_file(&mut self, _path: &[u8], _bytes: &[u8]) -> bool {
        false
    }
    /// The entries of `dir`, named as a word spells it (`""` for the
    /// working directory), that a wildcard is matched against. A host with
    /// no filesystem lists nothing, so every pattern stays as typed.
    fn list_dir(&mut self, _dir: &[u8]) -> Listed {
        Vec::new()
    }
}
