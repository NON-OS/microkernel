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

//! What the spawn gate established, kept until a pid exists to record it
//! against.

use crate::security::attest_registry::{record_attested, record_namespace};
use crate::security::capsule_attest::Proved;
use crate::security::dev_roots::Authority;

pub(crate) struct Preflighted {
    /// What the spawn gate proved and who proved it, recorded once a pid
    /// exists. `None` when nothing was proved.
    pub proved: Option<Proved>,
    pub install_caps: u64,
    /// `(required | optional) & image ceiling`: the most a grant may give.
    pub envelope: u64,
    /// The publisher-signed identity of manifest and image, checked by
    /// `verify_with_publisher`.
    pub capsule_id: [u8; 32],
    /// BLAKE3 of the namespace of the verified manifest: whose bound machine keys
    /// the capsule may derive, if the vendor root proved it.
    pub namespace_hash: [u8; 32],
    /// Spawned from the namespace of the system.
    pub system: bool,
    /// The services its signed manifest lets it send to; None for a v3
    /// manifest a development kernel admitted (INT-2026-001).
    pub ipc_peers: Option<alloc::sync::Arc<[alloc::string::String]>>,
    /// The gate BLAKE3 of the whole ELF: what its copies must measure.
    pub measured: [u8; 32],
    /// The required caps of the manifest.
    pub required: u64,
    /// The tool tree of the verified namespace, None for any other.
    pub tree: Option<&'static crate::security::local_build::tool_trees::ToolTree>,
    /// The verified namespace is that of a tool (sign_mask.rs).
    pub tool_namespace: bool,
}

impl Preflighted {
    /*
     * Written by install before the pid can run, so its first call already
     * finds it. What goes in is the measurement the gate checked, never
     * one recomputed from the image. A capsule that ran on a publisher
     * signature alone is recorded under that authority rather than left out:
     * the registry claims to be complete, and a receipt that omits a running
     * program is the one lie a verifier cannot catch.
     */
    pub(super) fn record(&self, pid: u32) {
        let (measurement, authority) = match self.proved {
            Some(proved) => (proved.measurement, proved.authority),
            None => (self.capsule_id, Authority::Publisher),
        };
        record_attested(pid, measurement, super::profile_gate::caps(self.install_caps), authority);
        record_namespace(pid, self.namespace_hash);
        crate::process::mark_tool_namespace(pid, self.tool_namespace);
        if self.system {
            crate::process::core::spawn_tier::mark_system(pid);
        }
        if let Some(peers) = &self.ipc_peers {
            crate::process::set_ipc_peers(pid, peers.clone());
        }
        // A proved program may start copies of itself, with what it was
        // installed with now (admitted_copies); one on a publisher
        // signature alone may not.
        if self.proved.is_some() {
            use crate::kernel_core::process_spawn::capsule_spawn::admitted_copies as copies;
            let admitted = copies::Admitted {
                installed: crate::process::caps::bits(pid).unwrap_or(0),
                required: self.required,
                namespace_hash: self.namespace_hash,
                tool_namespace: self.tool_namespace,
                tree: self.tree.is_some(),
                ipc_peers: self.ipc_peers.clone(),
            };
            copies::record(self.measured, admitted);
        }
    }
}
