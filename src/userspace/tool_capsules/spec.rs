// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One embedded tool capsule and how it spawns. The identity and the signed,
//! attested artifacts are data; the capability set and trust anchor are the same
//! for every tool, so a tool is a value, not a hand-written module.

extern crate alloc;

#[cfg(any(
    feature = "nonos-tool-capsules",
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-wasm"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-libcxx-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-std"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-lua-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-ruby-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-perl-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-php-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-ocaml-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-java-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-erlang-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-rustc-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-std"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-haskell-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-elixir-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-r-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-swift-embedded-test")
))]
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::kernel_core::process_spawn::capsule_spawn::{Start, ToolStart};
use crate::security::local_build::start_rule::StartedBy;
use crate::security::local_build::tool_trees::tree_of_name;
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

/// A tool capsule baked into the kernel image: its endpoint identity and the
/// signed cert, manifest, and STARK attestation trailer the spawner verifies.
pub(super) struct ToolCapsule {
    pub(super) name: &'static str,
    pub(super) service_port: u32,
    pub(super) reply_inbox: &'static str,
    pub(super) reply_port: u32,
    pub(super) elf: crate::kernel_core::capsule_piece::Piece,
    pub(super) cert: crate::kernel_core::capsule_piece::Piece,
    pub(super) manifest: crate::kernel_core::capsule_piece::Piece,
    pub(super) attestation: crate::kernel_core::capsule_piece::Piece,
    /// What the tool is spawned with. Generated crates.io tools get the
    /// sandbox set; a first-party tool declares more at its registry entry,
    /// and the manifest it ships with has to agree or the spawn refuses.
    pub(super) caps: u64,
}

/// Execute, IPC, memory and the filesystem: what every crates.io tool runs with. FileSystem because
/// a tool opens the files the person names through std::fs, which the std platform layer sends to
/// vfs, and vfs serves only a holder of it. Every generated manifest names the same set, required
/// and as its ceiling (tools/nonos-app), or the spawn gate refuses the grant.
#[cfg(any(
    feature = "nonos-tool-capsules",
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-wasm"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-libcxx-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-std"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-lua-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-ruby-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-perl-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-php-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-ocaml-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-java-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-erlang-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-rustc-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-std"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-haskell-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-elixir-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-r-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-swift-embedded-test")
))]
pub(super) const SANDBOX_CAPS: u64 = Capability::CoreExec.bit()
    | Capability::IPC.bit()
    | Capability::Memory.bit()
    | Capability::FileSystem.bit();

impl ToolCapsule {
    /// Verify the artifacts under the baked trust anchor and spawn the tool with the caps its entry
    /// declares, less LocalSign and ProcessSpawn on a release kernel (release_strip.rs). Parented
    /// to the caller, which feeds its stdin and drains its stdout; `argv` (a NUL-separated
    /// `name\0arg1\0...` blob) becomes the argument vector of the tool. A tool of a tool tree
    /// carries a `ToolStart` naming `by`, and no other does. A blob whose first word the tool
    /// receives is in the form of a start header is refused first (tool_argv.rs). Returns the pid.
    pub(super) fn spawn_with_args(&self, argv: &[u8], by: StartedBy) -> Result<u32, SpawnError> {
        let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
            .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
        let spec = CapsuleSpecVerified {
            name: self.name,
            service_port: self.service_port,
            reply_inbox: self.reply_inbox,
            reply_port: self.reply_port,
            elf: self.elf,
            nonos_id_cert_bytes: self.cert,
            manifest_bytes: self.manifest,
            attestation_trailer: self.attestation,
            target_triple: env!("NONOS_USER_TARGET"),
            requested_caps: super::release_strip::start_request(self.caps),
            debug_tag: b"",
        };
        let vec = super::tool_argv::tool_words(argv).map_err(|_| SpawnError::StartHeader)?;
        let argv = (!vec.is_empty()).then_some(vec);
        let tool = tree_of_name(self.name).map(|tree| ToolStart { tree, started_by: by });
        let start = Start { tool, holder: None, toolchains: None };
        let stdio = crate::process::stdio_route::Routes::DEFAULT;
        capsule_spawn::spawn_verified_start(&spec, &trust_anchor, None, None, argv, stdio, start)
    }
}
