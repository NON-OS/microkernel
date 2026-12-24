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

//! Enrollment tool. Commits capsule and kernel contexts to one policy tree and
//! emits the path trailer of each slot, the trailer the attestation gates fold. The
//! tree is padded to the gates' depth with a leaf of the Pad kind, which no gate
//! asks for; every trailer is re-checked with the gates' own check before it is
//! written; and the whole tree is written down as a transcript, from which the
//! root can be rebuilt with nothing else.

extern crate alloc;

// The measurement of the Apple first stage from its build, the code
// nonos-apple-boot-object reads it with.
mod aggregate;
mod aggregate_bench;
#[cfg(test)]
mod aggregate_record_tests;
mod aggregate_root;
#[cfg(test)]
mod aggregate_root_tests;
#[cfg(test)]
mod aggregate_tests;
#[cfg(test)]
mod aggregate_timed_tests;
#[path = "../../tools/nonos-apple-boot-object/src/stage_measure.rs"]
mod apple_stage;
mod commands;
mod context;
mod derive;
#[path = "../../tools/nonos-apple-boot-object/src/elf_symbol.rs"]
mod elf_symbol;
mod exact;
mod io;
mod measure;
mod native;
#[cfg(test)]
mod native_boot_tests;
mod policy;
mod selftest;
mod selftest_derive;
mod selftest_stark;
mod slot;
mod stark;
#[cfg(test)]
mod stark_refusal_tests;
mod transcript;
mod variants;
mod verify;

fn usage() -> ! {
    io::die(
        "usage:\n  \
         nonos-stark-enroll selftest\n  \
         nonos-stark-enroll aggregate <trust-dir> <out-dir> (development)\n  \
         nonos-stark-enroll aggregate-bench <trust-dir> <count> (development)\n  \
         nonos-stark-enroll aggregate-check <trust-dir> <out-dir> (development)\n  \
         nonos-stark-enroll aggregate-root bytes <aggregate-dir> <trust-dir> <kernel.elf> <out>\n  \
         nonos-stark-enroll aggregate-root install <aggregate-dir> <trust-dir> <kernel.elf> <bytes> <ed25519.sig> <mldsa65.sig> [--release <key-manifest.json>]\n  \
         nonos-stark-enroll aggregate-root sign <bytes> <ed25519.seed> <mldsa65.seed> <out-prefix>\n  \
         nonos-stark-enroll kernel <kernel-image> <root.bin> <trailer.bin>\n  \
         nonos-stark-enroll bootloader <bootloader.efi> <root.bin> <trailer.bin>\n  \
         nonos-stark-enroll apple-stage1 <stage.elf> <stage.bin> <root.bin> <trailer.bin>\n  \
         nonos-stark-enroll kernel-native <kernel-image> <root.bin> <trailer.bin> (development)\n  \
         nonos-stark-enroll bootloader-native <bootloader.efi> <root.bin> <trailer.bin> (development)\n  \
         nonos-stark-enroll capsules <root.bin> <CAPS:image:trailer-out> ...\n  \
         nonos-stark-enroll verify <root.bin> <CAPS:image:trailer> ...\n  \
         nonos-stark-enroll verify-exact <root.bin> <CAPS:image:trailer> ...\n  \
         nonos-stark-enroll verify-kernel <root.bin> <kernel-image> <trailer>\n  \
         nonos-stark-enroll verify-bootloader <root.bin> <bootloader.efi> <trailer>\n  \
         nonos-stark-enroll recompute <root.bin.transcript>\n  \
         nonos-stark-enroll refusal-variants <root.bin> <CAPS:image:trailer> <outdir>\n  \
         nonos-stark-enroll authenticode <image.efi>",
    )
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match (a.get(1).map(String::as_str), a.len()) {
        (Some("selftest"), 2) => selftest::run(),
        (Some("aggregate"), 4) => aggregate::run(&a[2], &a[3]),
        (Some("aggregate-bench"), 4) => aggregate_bench::run(&a[2], &a[3]),
        (Some("aggregate-check"), 4) => aggregate_bench::check(&a[2], &a[3]),
        (Some("aggregate-root"), 7) if a[2] == "bytes" => {
            aggregate_root::run_bytes(&a[3], &a[4], &a[5], &a[6])
        }
        (Some("aggregate-root"), 7) if a[2] == "sign" => {
            aggregate_root::run_sign(&a[3], &a[4], &a[5], &a[6])
        }
        (Some("aggregate-root"), n) if n >= 9 && a[2] == "install" => {
            aggregate_root::run_install(&a[3..])
        }
        (Some("kernel"), 5) => commands::kernel(&a[2], &a[3], &a[4], false),
        (Some("bootloader"), 5) => commands::bootloader(&a[2], &a[3], &a[4], false),
        (Some("apple-stage1"), 6) => commands::apple_stage1(&a[2], &a[3], &a[4], &a[5]),
        (Some("kernel-native"), 5) => commands::kernel(&a[2], &a[3], &a[4], true),
        (Some("bootloader-native"), 5) => commands::bootloader(&a[2], &a[3], &a[4], true),
        (Some("capsules"), n) if n >= 4 => commands::capsules(&a[2], &a[3..]),
        (Some("verify"), n) if n >= 4 => verify::verify_capsules(&a[2], &a[3..]),
        (Some("verify-exact"), n) if n >= 4 => verify::verify_exact(&a[2], &a[3..]),
        (Some("verify-kernel"), 5) => verify::verify_kernel(&a[2], &a[3], &a[4]),
        (Some("verify-bootloader"), 5) => verify::verify_bootloader(&a[2], &a[3], &a[4]),
        (Some("recompute"), 3) => commands::recompute_file(&a[2]),
        (Some("refusal-variants"), 5) => variants::run(&a[2], &a[3], &a[4]),
        (Some("authenticode"), 3) => println!("{}", io::hex(&measure::authenticode_of(&a[2]))),
        _ => usage(),
    }
}
