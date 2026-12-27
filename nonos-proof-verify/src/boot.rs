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

//! `boot FILE [--image IMAGE] [--root ROOT]`: the NBEX1 file a machine
//! exported of its own boot, checked here as its gate checked it. The words
//! are held to the root and the measurement the file names, then the trailer
//! to the gate of its slot (`nonos-boot-check`). With `--image`, the
//! measurement is taken here from the image instead of from the file; with
//! `--root`, the root must be that file's. The facts are printed as what the
//! machine stated, never as proven.

use nonos_boot_check::export::{check_export, decode, Refused};
use nonos_boot_check::statement::{format_of, proof_of};
use nonos_boot_check::Slot;

use crate::cli::Output;
use crate::report::{q, Verdict};
use crate::run::Reader;
use crate::{hex, release_of};

struct Args {
    file: String,
    image: Option<String>,
    root: Option<String>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let (mut file, mut image, mut root) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let (slot, v) = match a.as_str() {
            "--json" => continue,
            "--image" => (&mut image, it.next()),
            "--root" => (&mut root, it.next()),
            o if o.starts_with('-') && o.len() > 1 => return Err(format!("unknown option {o}")),
            _ => (&mut file, Some(a)),
        };
        let v = v.ok_or(format!("{a} needs a value"))?;
        if slot.replace(v.clone()).is_some() {
            return Err(format!("{a} given twice"));
        }
    }
    Ok(Args { file: file.ok_or("boot needs the exported file")?, image, root })
}

fn measure(slot: Slot, bytes: &[u8]) -> Result<[u8; 32], String> {
    nonos_boot_check::image::measure(slot, bytes).ok_or_else(|| "the loader is not a PE".into())
}

fn why(r: Refused, slot: Slot) -> String {
    match r {
        Refused::Shape => "not an NBEX1 file, or cut short".into(),
        Refused::Words => "the words are not the statement of its root and measurement".into(),
        Refused::Gate(e) => format!("the {} gate refused it: {e:?}", slot.name()),
    }
}

pub fn command(args: &[String], read: Reader, json: bool) -> Output {
    let fail = |code: Verdict, e: String| Output {
        code: code.exit_code(),
        stdout: String::new(),
        stderr: format!("nonos-proof-verify: {e} (try --help)\n"),
    };
    let a = match parse(args) {
        Ok(a) => a,
        Err(e) => return fail(Verdict::CouldNotCheck, e),
    };
    let bytes = match read(&a.file) {
        Ok(b) => b,
        Err(e) => return fail(Verdict::CouldNotCheck, e),
    };
    let e = match decode(&bytes) {
        Ok(e) => e,
        Err(r) => {
            return fail(Verdict::CouldNotCheck, format!("{}: {}", a.file, why(r, Slot::Kernel)))
        }
    };
    let s = &e.statement;
    let mut held: Vec<(String, Result<(), String>)> = Vec::new();
    if let Some(path) = &a.image {
        let m = read(path).and_then(|b| measure(s.slot, &b));
        match m {
            Ok(m) => held.push((
                format!("measurement of {path}"),
                (m == s.measurement).then_some(()).ok_or(format!(
                    "{} is not {}",
                    hex(&m),
                    hex(&s.measurement)
                )),
            )),
            Err(err) => return fail(Verdict::CouldNotCheck, err),
        }
    }
    if let Some(path) = &a.root {
        match read(path) {
            Ok(r) if r.len() == 32 => held.push((
                format!("root of {path}"),
                (r[..] == s.root[..]).then_some(()).ok_or(format!(
                    "{} is not {}",
                    hex(&r),
                    hex(&s.root)
                )),
            )),
            Ok(_) => return fail(Verdict::CouldNotCheck, format!("{path} is not 32 bytes")),
            Err(err) => return fail(Verdict::CouldNotCheck, err),
        }
    }
    held.push(("statement and proof".into(), check_export(&e).map_err(|r| why(r, s.slot))));
    let passed = held.iter().all(|(_, r)| r.is_ok());
    let verdict = if passed { Verdict::Verified } else { Verdict::Failed };
    let proof = proof_of(s.slot, &e.trailer);
    let format = proof.and_then(format_of).map_or_else(|| "none".into(), |f| f.to_string());
    let size = proof.map_or(0, <[u8]>::len);
    let root_name = release_of(&s.root).filter(|r| r.kind == s.slot.kind()).map_or_else(
        || "development root, not a release".into(),
        |r| format!("the release {} ({})", r.name, r.file),
    );
    let words: Vec<String> = s.words.iter().map(|w| format!("{w:016x}")).collect();
    let stdout = if json {
        let held: Vec<String> = held
            .iter()
            .map(|(what, r)| {
                format!(
                    "{{\"check\":{},\"held\":{}{}}}",
                    q(what),
                    r.is_ok(),
                    r.as_ref().err().map_or_else(String::new, |e| format!(",\"why\":{}", q(e)))
                )
            })
            .collect();
        format!(
            "{{\"command\":\"boot\",\"exit_code\":{},\"verdict\":{},\"slot\":{},\"root\":{},\"root_is\":{},\"measurement\":{},\"epoch\":{},\"words\":[{}],\"proof_format\":{},\"proof_bytes\":{size},\"checks\":[{}],\"facts_stated_not_proven\":{}}}\n",
            verdict.exit_code(),
            q(if passed { "verified" } else { "failed" }), q(s.slot.name()), q(&hex(&s.root)), q(&root_name),
            q(&hex(&s.measurement)), s.epoch,
            words.iter().map(|w| q(w)).collect::<Vec<_>>().join(","), q(&format), held.join(","), q(&e.facts)
        )
    } else {
        let mut t = format!(
            "boot export {}\nslot {}\nroot {}  {root_name}\n",
            a.file,
            s.slot.name(),
            hex(&s.root)
        );
        let m = if a.image.is_some() {
            ""
        } else {
            "  stated by the machine; give --image to measure it here"
        };
        t += &format!(
            "measurement {}{m}\nepoch {}\nstatement words {}\n",
            hex(&s.measurement),
            s.epoch,
            words.join(" ")
        );
        t += &format!("proof format {format}, {size} bytes\n");
        for (what, r) in &held {
            t += &match r {
                Ok(()) => format!("held     {what}\n"),
                Err(e) => format!("REFUSED  {what}: {e}\n"),
            };
        }
        t += if passed { "verified\n" } else { "failed\n" };
        if !e.facts.is_empty() {
            t += "facts stated by the machine, not proven:\n";
            e.facts.lines().for_each(|l| t += &format!("  {l}\n"));
        }
        t
    };
    Output { code: verdict.exit_code(), stdout, stderr: String::new() }
}
