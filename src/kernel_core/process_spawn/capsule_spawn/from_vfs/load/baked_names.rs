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

//! The service names the spawn sites of this kernel image declare,
//! each with the namespace its capsule is signed under. A capsule loaded at
//! run time may declare one, or a name under one, only when it is signed
//! under that same namespace: the identity of the spawn site, which only the
//! NONOS root signs. The reservation holds whether or not it is run separately,
//! and ends only when a later signed image drops the spawn site. An empty
//! namespace means no load may take the name. `scripts/check_baked_names.py`
//! holds the lists to the spawn sites; `baked_apps.rs` has the apps.

/// Families the kernel trusts by name: the held drivers (`held_table.rs`) and
/// the network stack. A member is `systems.nonos.<its name>` alone.
pub(crate) const FAMILIES: &[&str] = &["driver", "net"];

/// The core services, the desktop and the proof services.
pub(crate) const CORE: &[(&str, &str)] = &[
    ("acpi", "systems.nonos.acpi"),
    ("attest", "systems.nonos.attest"),
    ("audio.server", "systems.nonos.audio.server"),
    ("clipboard", "systems.nonos.clipboard"),
    ("compositor", "systems.nonos.compositor"),
    ("crypto_pool", "systems.nonos.crypto"),
    ("desktop_shell", "systems.nonos.desktop_shell"),
    // The drive service (nonos-capsule-drives), in a development image.
    ("drives", "systems.nonos.drives"),
    ("engine.tide", "systems.nonos.tide"),
    ("entropy_pool", "systems.nonos.entropy"),
    ("image_codec", "systems.nonos.image_codec"),
    ("input_router", "systems.nonos.input_router"),
    ("installer", "systems.nonos.installer"),
    ("keyring", "systems.nonos.keyring"),
    // A lab build check of net.raw (nonos-capsule-lab-probe).
    ("lab.probe", "systems.nonos.lab.probe"),
    // A the served endpoint of Linux run: the kernel registers it (MkServeOne,
    // services/registry/serve_rule.rs), and no load may take it.
    ("linux.serve", ""),
    ("login", "systems.nonos.login"),
    ("market.index", "systems.nonos.market"),
    ("nonos.prove.fetch", "systems.nonos.prove.fetch"),
    ("nonos.shield", "systems.nonos.shield"),
    ("nox_probe", "systems.nonos.nox_probe"),
    ("nox_settle", "systems.nonos.nox_settle"),
    ("nsh.attest", "systems.nonos.nsh.attest"),
    ("nsh.front", "systems.nonos.nsh.front"),
    ("payment", "systems.nonos.payment"),
    ("policy", "systems.nonos.policy"),
    ("power", "systems.nonos.power"),
    ("proof_io", "systems.nonos.proof_io"),
    ("ramfs", "systems.nonos.ramfs"),
    // The platform-records probe (nonos-capsule-records).
    ("records.probe", "systems.nonos.records.probe"),
    ("shield_vectors", "systems.nonos.shield_vectors"),
    ("go_proof", "systems.nonos.go_proof"),
    ("go_tests", "systems.nonos.go_tests"),
    ("spawn_proof", "systems.nonos.spawn_proof"),
    ("std_proof", "systems.nonos.std_proof"),
    ("std_tests", "systems.nonos.std_tests"),
    ("test.attack", "systems.nonos.test.attack"),
    ("test.stage_reaper", "systems.nonos.test.stage_reaper"),
    ("tokio_smoke", "systems.nonos.tokio_smoke"),
    ("toolkit", "systems.nonos.toolkit"),
    ("user_files", "systems.nonos.user_files"),
    ("vfs_pool", "systems.nonos.vfs"),
    ("wallpaper", "systems.nonos.wallpaper"),
    ("wallpaper_catalog", "systems.nonos.wallpaper_catalog"),
    ("wasm_spec", "systems.nonos.wasm_spec"),
    ("wm", "systems.nonos.wm"),
];
