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

//! nonos-apple-boot-object --stage-raw <boot.bin> --stage-elf <elf>
//!     --kernel <kernel_attested.bin> --ed25519-pub <file>
//!     --mldsa65-pub <file> --attest-root <file> --floor <n> --output <file>

use std::process::ExitCode;

use nonos_apple_boot_object::{compose, elf_symbol, public_key, Trust};
use sha2::{Digest, Sha256};

const FLAGS: [&str; 8] = [
    "--stage-raw",
    "--stage-elf",
    "--kernel",
    "--ed25519-pub",
    "--mldsa65-pub",
    "--attest-root",
    "--floor",
    "--output",
];

fn flags(args: &[String]) -> Result<[String; 8], String> {
    let mut found: [Option<String>; 8] = Default::default();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let i = FLAGS.iter().position(|f| f == flag).ok_or(format!("unknown argument {flag}"))?;
        let value = it.next().ok_or(format!("{flag} takes a value"))?;
        if found[i].replace(value.clone()).is_some() {
            return Err(format!("{flag} given twice"));
        }
    }
    let mut out: [String; 8] = Default::default();
    for (i, v) in found.into_iter().enumerate() {
        out[i] = v.ok_or(format!("{} is required", FLAGS[i]))?;
    }
    Ok(out)
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

/// The enrolled root as nonos-stark-enroll writes it: 32 bytes, never zero.
fn attest_root(data: &[u8]) -> Option<[u8; 32]> {
    let root: [u8; 32] = data.try_into().ok()?;
    (root != [0u8; 32]).then_some(root)
}

fn run(args: &[String]) -> Result<(), String> {
    let [raw, elf, kernel, ed, pq, root, floor, output] = flags(args)?;
    let image_end = elf_symbol::symbol(&read(&elf)?, "__image_end")
        .map_err(|e| format!("{elf}: __image_end: {e:?}"))?;
    let trust = Trust {
        ed25519: public_key::ed25519(&read(&ed)?)
            .ok_or(format!("{ed}: neither a raw Ed25519 key nor its envelope"))?,
        mldsa65: public_key::mldsa65(&read(&pq)?)
            .ok_or(format!("{pq}: neither a raw ML-DSA-65 key nor its envelope"))?,
        attest_root: attest_root(&read(&root)?).ok_or(format!(
            "{root}: not a 32-byte enrolled root (nonos-stark-enroll kernel), or zero"
        ))?,
        floor: floor.trim().parse().map_err(|_| format!("--floor {floor}: not a u32"))?,
    };
    let object = compose(&read(&raw)?, image_end, &read(&kernel)?, &trust)
        .map_err(|e| format!("refused: {e:?}"))?;
    let carried = nonos_apple_boot_object::check(&object, image_end, &trust)
        .map_err(|e| format!("refused on reading back: {e:?}"))?;
    std::fs::write(&output, &object).map_err(|e| format!("{output}: {e}"))?;
    let sha: String = Sha256::digest(&object).iter().map(|b| format!("{b:02x}")).collect();
    println!(
        "{output}: {} bytes, kernel {} bytes at 0x{:x}, rollback index {} (floor {})",
        object.len(),
        carried.len,
        image_end + 16,
        carried.rollback_index,
        trust.floor
    );
    println!("SHA-256 {sha}");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("nonos-apple-boot-object: {why}");
            ExitCode::FAILURE
        }
    }
}
