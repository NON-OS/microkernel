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

//! Parse trailer verification arguments.

use crate::run::{Mode, Request};

/// The arguments as a request, or why they are not one.
pub fn parse(args: &[String]) -> Result<Request, String> {
    let (verb, rest) = args.split_first().ok_or("no command given")?;
    let mut root = None;
    let mut image = None;
    let mut caps = None;
    let mut allow_dev = false;
    let mut free = Vec::new();
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--root" => set(&mut root, "--root", value("--root")?)?,
            "--image" => set(&mut image, "--image", value("--image")?)?,
            "--caps" => set(&mut caps, "--caps", value("--caps")?)?,
            "--allow-dev" => allow_dev = true,
            "--json" => {}
            "--" => free.extend(it.by_ref().cloned()),
            o if o.starts_with('-') && o.len() > 1 => return Err(format!("unknown option {o}")),
            _ => free.push(a.clone()),
        }
    }
    let need = |o: Option<String>, name: &str| o.ok_or(format!("{verb} needs {name}"));
    let refuse = |o: &Option<String>, name: &str| match o {
        Some(_) => Err(format!("{verb} takes no {name}")),
        None => Ok(()),
    };
    let mode = match verb.as_str() {
        "capsule" => Mode::Capsule {
            image: need(image, "--image")?,
            caps: parse_caps(&need(caps, "--caps")?)?,
        },
        "kernel" | "bootloader" => {
            refuse(&caps, "--caps")?;
            let image = need(image, "--image")?;
            if verb == "kernel" {
                Mode::Kernel { image }
            } else {
                Mode::Bootloader { image }
            }
        }
        "transcript" => {
            refuse(&image, "--image")?;
            refuse(&caps, "--caps")?;
            if free.is_empty() {
                return Err("transcript needs the transcript file".into());
            }
            Mode::Transcript { file: free.remove(0) }
        }
        other => return Err(format!("unknown command {other}")),
    };
    if !matches!(mode, Mode::Transcript { .. }) && root.is_none() {
        return Err(format!("{verb} needs --root"));
    }
    if free.is_empty() {
        return Err("no trailer given".into());
    }
    Ok(Request { mode, root, trailers: free, allow_dev })
}

fn set(slot: &mut Option<String>, name: &str, v: String) -> Result<(), String> {
    match slot.replace(v) {
        Some(_) => Err(format!("{name} given twice")),
        None => Ok(()),
    }
}

/// A capability word in hex, `0x` optional, at most 16 digits.
fn parse_caps(s: &str) -> Result<u64, String> {
    let h = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s);
    if h.is_empty() || h.len() > 16 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("--caps {s} is not a hex capability word"));
    }
    u64::from_str_radix(h, 16).map_err(|_| format!("--caps {s} is not a hex capability word"))
}
