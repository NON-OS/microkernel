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

//! The local build itself, from the inside: it reaches its file root and
//! nothing else.

use std::io::ErrorKind;
use std::process::Command;

use super::{ENOENT, MDRD, MFRT, MGPD, MSVL, MTRN, ROOT, WS};
use crate::raw::{self, call1, call4};

/// The child: one `LOCAL ok` or `LOCAL bad` line per check, exit 0 when all
/// held.
pub fn child() -> i32 {
    let mut bad = 0;
    let mut check = |name: &str, r: Result<String, String>| match r {
        Ok(d) => println!("LOCAL ok {name}: {d}"),
        Err(d) => {
            bad += 1;
            println!("LOCAL bad {name}: {d}");
        }
    };
    let refused = |r: std::io::Result<Vec<u8>>| match r {
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Ok("refused".to_string()),
        Err(e) => Err(format!("{e}, not PermissionDenied")),
        Ok(b) => Err(format!("read {} bytes", b.len())),
    };
    check("its root", {
        let pid = call1(MGPD, 0);
        let mut buf = [0u8; 256];
        let n = call4(MFRT, pid as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
        match buf.get(..n.max(0) as usize) {
            Some(r) if n > 0 && r == ROOT.as_bytes() => Ok(ROOT.into()),
            _ => Err(format!("MkFileRoot returned {n}")),
        }
    });
    check(
        "reads inside",
        match std::fs::read("src/in.txt") {
            Ok(b) if b == b"inside" => Ok("src/in.txt".into()),
            other => Err(format!("{other:?}")),
        },
    );
    check("writes inside", {
        let r = std::fs::create_dir_all("target/out")
            .and_then(|()| std::fs::write("target/out/gen.rs", b"// generated"))
            .and_then(|()| std::fs::rename("target/out/gen.rs", "target/out/lib.rs"))
            .and_then(|()| std::fs::read("target/out/lib.rs"));
        match r {
            Ok(b) if b == b"// generated" => Ok("target/out/lib.rs".into()),
            other => Err(format!("{other:?}")),
        }
    });
    check("outside", refused(std::fs::read(format!("{WS}/secret.txt"))));
    check("a sibling prefix", refused(std::fs::read(format!("{WS}/crate2/x.txt"))));
    check("climbing out", refused(std::fs::read("../secret.txt")));
    check(
        "the store root",
        match std::fs::read_dir("/") {
            Err(e) if e.kind() == ErrorKind::PermissionDenied => Ok("refused".into()),
            other => Err(format!("{:?}", other.map(|_| "listed"))),
        },
    );
    check(
        "spawning",
        match Command::new("/capsules/spawn_proof").arg("child").output() {
            Err(e) if e.kind() == ErrorKind::PermissionDenied => Ok("refused".into()),
            other => Err(format!("{:?}", other.map(|o| o.status))),
        },
    );
    check(
        "a tool",
        match call4(MTRN, b"tool.install".as_ptr() as u64, 12, 0, 0) {
            raw::EPERM => Ok("EPERM".into()),
            rc => Err(format!("MkToolRun returned {rc}")),
        },
    );
    check(
        "the data volume",
        match call4(MDRD, 0, 0, 0, 0) {
            raw::EPERM => Ok("EPERM".into()),
            rc => Err(format!("MkDataRead returned {rc}")),
        },
    );
    check(
        "another service",
        match call4(MSVL, b"spawn_proof".as_ptr() as u64, 11, 0, 0) {
            ENOENT => Ok("spawn_proof: ENOENT".into()),
            rc => Err(format!("MkServiceLookup returned {rc}")),
        },
    );
    if bad == 0 {
        0
    } else {
        1
    }
}
