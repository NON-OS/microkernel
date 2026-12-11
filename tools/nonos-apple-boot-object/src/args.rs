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

//! The flags of the tool: eight required, then the evidence pair, which an
//! object must carry unless `--no-evidence` says it is meant to go without:
//! a stage with none stops at the check of the kernel.

pub const REQUIRED: usize = 8;
const FLAGS: [&str; REQUIRED + 2] = [
    "--stage-raw",
    "--stage-elf",
    "--kernel",
    "--ed25519-pub",
    "--mldsa65-pub",
    "--attest-root",
    "--floor",
    "--output",
    "--stage-trailer",
    "--boot-record",
];

pub type Given = ([String; REQUIRED], Option<(String, String)>);

pub fn flags(args: &[String]) -> Result<Given, String> {
    let mut found: [Option<String>; REQUIRED + 2] = Default::default();
    let mut it = args.iter();
    let mut without = false;
    while let Some(flag) = it.next() {
        if flag == "--no-evidence" {
            without = true;
            continue;
        }
        let i = FLAGS.iter().position(|f| f == flag).ok_or(format!("unknown argument {flag}"))?;
        let value = it.next().ok_or(format!("{flag} takes a value"))?;
        if found[i].replace(value.clone()).is_some() {
            return Err(format!("{flag} given twice"));
        }
    }
    let [trailer, record] = [found[REQUIRED].take(), found[REQUIRED + 1].take()];
    let evidence = match (trailer, record) {
        (Some(_), Some(_)) if without => {
            return Err("--no-evidence with --stage-trailer and --boot-record".into())
        }
        (Some(t), Some(r)) => Some((t, r)),
        (None, None) if without => None,
        (None, None) => {
            return Err("no --stage-trailer and --boot-record: the kernel would stop at its \
                check of the stage; pass --no-evidence for an object meant to go without"
                .into())
        }
        _ => return Err("--stage-trailer and --boot-record go together".into()),
    };
    let mut out: [String; REQUIRED] = Default::default();
    for (i, v) in found.into_iter().take(REQUIRED).enumerate() {
        out[i] = v.ok_or(format!("{} is required", FLAGS[i]))?;
    }
    Ok((out, evidence))
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
