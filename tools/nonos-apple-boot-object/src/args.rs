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

//! The flags of the tool: eight required, the evidence pair optional.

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
    while let Some(flag) = it.next() {
        let i = FLAGS.iter().position(|f| f == flag).ok_or(format!("unknown argument {flag}"))?;
        let value = it.next().ok_or(format!("{flag} takes a value"))?;
        if found[i].replace(value.clone()).is_some() {
            return Err(format!("{flag} given twice"));
        }
    }
    let [trailer, record] = [found[REQUIRED].take(), found[REQUIRED + 1].take()];
    let evidence = match (trailer, record) {
        (Some(t), Some(r)) => Some((t, r)),
        (None, None) => None,
        _ => return Err("--stage-trailer and --boot-record go together".into()),
    };
    let mut out: [String; REQUIRED] = Default::default();
    for (i, v) in found.into_iter().take(REQUIRED).enumerate() {
        out[i] = v.ok_or(format!("{} is required", FLAGS[i]))?;
    }
    Ok((out, evidence))
}
