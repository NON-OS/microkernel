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

// Generating the trust anchors a NONOS loader is built with: the Ed25519
// signing key's public half and key id, the ML-DSA-65 public key, whether both
// are the published release keys, and the kernel's enrolled self-attestation
// root, each written into OUT_DIR for the loader's crypto to include. Shared by include! between the UEFI loader's
// build script and nonos-apple-stage1's, so both enforce the same keys.
//
// The including script provides `production_mode()`, `dev_mode()` and
// `build_timestamp_secs()`, and the `env`, `fs`, `Write` and `Path` imports.

// The code is in parts under build_trust/, each included here, so that both
// build scripts that include this file include all of it.
include!("build_trust/keys.rs");
include!("build_trust/key_class.rs");
include!("build_trust/public_key.rs");
include!("build_trust/signing_key.rs");
include!("build_trust/attest_root.rs");
