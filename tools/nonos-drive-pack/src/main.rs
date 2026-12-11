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

//! nonos-drive-pack DIR OUT --serial N [--role packages|models] [--label TEXT] [--sha256]
//!     [--add DEST=FILE]...
//!
//! Packs DIR into the image OUT: every file, directory and symbolic link
//! under it, by its path from DIR. A link is kept as a link, never followed.
//! --sha256 records the SHA-256 of each file, which a models drive needs.
//! --serial is the serial of the image, above every earlier image of those of this drive:
//! a reader refuses one below the floor it holds. With --sign-ed25519 and
//! --sign-mldsa65, seed files as nonos-sign writes them, the header is signed
//! with both keys; without them the image is unsigned (sign.rs).
//! Anything else (a device, a socket, a fifo) is refused. Each --add puts one
//! more host file at DEST on the drive (add.rs).

mod add;
mod sign;
mod walk;

use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::process::ExitCode;

use nonos_pkg_drive::pack::pack;
use nonos_pkg_drive::Role;

struct Args {
    dir: PathBuf,
    out: PathBuf,
    role: Role,
    label: String,
    sha256: bool,
    serial: u64,
    sign: Option<(PathBuf, PathBuf)>,
    adds: Vec<(Vec<u8>, String)>,
}

fn args() -> Result<Args, String> {
    let mut rest = std::env::args().skip(1);
    let (mut pos, mut role, mut label, mut sha256) = (Vec::new(), Role::Packages, String::new(), false);
    let mut serial = None;
    let (mut ed, mut ml) = (None, None);
    let mut adds = Vec::new();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--role" => {
                role = match rest.next().as_deref() {
                    Some("packages") => Role::Packages,
                    Some("models") => Role::Models,
                    other => return Err(format!("--role takes packages or models, not {other:?}")),
                }
            }
            "--label" => label = rest.next().ok_or("--label takes a text")?,
            "--sha256" => sha256 = true,
            "--serial" => serial = rest.next().and_then(|n| n.parse().ok()),
            "--sign-ed25519" => ed = rest.next().map(PathBuf::from),
            "--sign-mldsa65" => ml = rest.next().map(PathBuf::from),
            "--add" => adds.push(add::parse(&rest.next().ok_or("--add takes DEST=FILE")?)?),
            _ if a.starts_with("--") => return Err(format!("no option {a}")),
            _ => pos.push(PathBuf::from(a)),
        }
    }
    let usage = "usage: nonos-drive-pack DIR OUT --serial N [--role packages|models] [--label TEXT] [--sha256] \
                 [--add DEST=FILE]... [--sign-ed25519 SEED --sign-mldsa65 SEED]";
    let sign = match (ed, ml) {
        (Some(e), Some(m)) => Some((e, m)),
        (None, None) => None,
        _ => return Err("--sign-ed25519 and --sign-mldsa65 go together: both signatures are required".into()),
    };
    match (<[PathBuf; 2]>::try_from(pos), serial) {
        (Ok([dir, out]), Some(serial)) => Ok(Args { dir, out, role, label, sha256, serial, sign, adds }),
        _ => Err(usage.into()),
    }
}

fn run() -> Result<(), String> {
    let a = args()?;
    let mut items = walk::items(&a.dir, a.sha256)?;
    add::add(&mut items, &a.adds, a.sha256)?;
    let out = File::create(&a.out).map_err(|e| format!("{}: {e}", a.out.display()))?;
    let h = pack(&items, a.role, &a.label, a.serial, BufWriter::new(out)).map_err(|e| format!("pack: {e}"))?;
    if let Some((ed, ml)) = &a.sign {
        sign::sign_image(&a.out, ed, ml)?;
    }
    println!(
        "nonos-drive-pack: {} entries, {} data bytes, {} chunks, image {} bytes",
        items.len(),
        h.data_bytes,
        h.chunks(),
        h.image_bytes
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nonos-drive-pack: {e}");
            ExitCode::FAILURE
        }
    }
}
