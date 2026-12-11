// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `tool_capsule!` macro: bake one tool signed artifacts into the image.

/// Build a `ToolCapsule` from its endpoint identity and its binary name. The ELF
/// path is given explicitly; the cert, manifest, and attestation trailer are
/// found by binary name under the trust directory. All paths resolve relative to
/// the invoking file, which is the registry.
macro_rules! tool_capsule {
    ($name:literal, $port:expr, $reply:literal, $reply_port:expr, $elf:expr, $bin:literal) => {
        tool_capsule!($name, $port, $reply, $reply_port, $elf, $bin, super::spec::SANDBOX_CAPS)
    };
    ($name:literal, $port:expr, $reply:literal, $reply_port:expr, $elf:expr, $bin:literal, $caps:expr) => {{
        use $crate::kernel_core::capsule_piece::Piece;
        #[cfg(not(feature = "nonos-capsule-blobs"))]
        const ELF: Piece = include_bytes!($elf);
        #[cfg(feature = "nonos-capsule-blobs")]
        const ELF: Piece = $crate::capsule_link!($bin, "elf");
        const CERT: Piece = $crate::capsule_trust!($bin, "nonos_id_cert");
        const MANIFEST: Piece = $crate::capsule_trust!($bin, "manifest");
        const ATTESTATION: Piece = $crate::capsule_trust!($bin, "zk_trailer");
        // A tool built in with an empty file never compiles (B-02).
        #[cfg(not(feature = "nonos-capsule-blobs"))]
        const _: () = assert!(
            !ELF.is_empty() && !CERT.is_empty() && !MANIFEST.is_empty() && !ATTESTATION.is_empty(),
            concat!("tool ", $bin, " built in with an empty image")
        );
        super::spec::ToolCapsule {
            caps: $caps,
            name: $name,
            service_port: $port,
            reply_inbox: $reply,
            reply_port: $reply_port,
            elf: ELF,
            cert: CERT,
            manifest: MANIFEST,
            attestation: ATTESTATION,
        }
    }};
}
