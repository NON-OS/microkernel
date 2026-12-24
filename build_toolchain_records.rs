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

//! Which toolchain records the kernel build embeds (adr/0024).

use std::env;
use std::path::PathBuf;

// The records are nonos-data/toolchains/records.bin, or the file
// NONOS_TOOLCHAIN_RECORDS names in a development build; a release refuses
// that name in declare_baked_trust before it calls this. The file is checked
// with the parser the packer writes it with, so a kernel never bakes
// records its own reader would refuse. The kernel reads it as
// NONOS_TOOLCHAIN_RECORDS_FILE (src/fs/toolchains/records.rs).
pub(super) fn declare_toolchain_records() -> Vec<nonos_toolchain_bundle::Record> {
    println!("cargo:rerun-if-env-changed=NONOS_TOOLCHAIN_RECORDS");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let file = match env::var_os("NONOS_TOOLCHAIN_RECORDS") {
        Some(f) => manifest.join(f),
        None => manifest.join("nonos-data/toolchains/records.bin"),
    };
    println!("cargo:rerun-if-changed={}", file.display());
    let bytes = std::fs::read(&file)
        .unwrap_or_else(|e| panic!("toolchain records {}: {e}", file.display()));
    let records = match nonos_toolchain_bundle::parse_records(&bytes) {
        Ok(records) => records,
        Err(e) => panic!("toolchain records {} refused: {e:?}", file.display()),
    };
    // The kernel holds the chunk hashes of a bundle for the boot from its
    // first read (src/fs/toolchains/serve.rs); their sum is held to a budget.
    let budget = nonos_toolchain_bundle::HASH_BUDGET;
    match nonos_toolchain_bundle::hash_bytes(&records) {
        Some(sum) if sum <= budget => {}
        sum => panic!("toolchain records {}: hashes {sum:?} past {budget}", file.display()),
    }
    // vfs holds the table of each bundle it mounts (capsule_vfs/src/bundles);
    // their sum is held to the heap vfs keeps for them.
    let tables = nonos_toolchain_bundle::TABLE_BUDGET;
    match nonos_toolchain_bundle::table_bytes(&records) {
        Some(sum) if sum <= tables => {}
        sum => panic!("toolchain records {}: tables {sum:?} past {tables}", file.display()),
    }
    println!("cargo:rustc-env=NONOS_TOOLCHAIN_RECORDS_FILE={}", file.display());
    records
}
