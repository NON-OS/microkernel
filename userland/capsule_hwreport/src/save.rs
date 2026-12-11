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

//! The default: the report written to a file in the home directory through
//! vfs, as other tools write theirs, under a name no file has yet. The path
//! and the exact report bytes are then written to the launcher. Nothing
//! leaves the machine. With `--with-receipt` the file holds the receipt
//! instead, after a warning that a receipt identifies the machine.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use crate::failed::Failed;
use crate::failed_save::SaveFailed;
use crate::gather::GIT_SHA;
use crate::out;
use crate::pure::save::{free, NoPath, Path, RECEIPT, REPORT};

const WARNING: &[u8] = b"hwreport: warning: a receipt carries the quote of the TPM of this \
machine, and its attestation key names the machine to whoever reads it.\n";

pub fn report(report: &[u8]) -> Result<(), Failed> {
    let path = store(REPORT, report)?;
    said(&path)?;
    out::all(report).map_err(Failed::Output)
}

pub fn receipt(report: &[u8]) -> Result<(), Failed> {
    out::all(WARNING).map_err(Failed::Output)?;
    let receipt = crate::seal::receipt(report)?;
    let path = store(RECEIPT, &receipt)?;
    said(&path)?;
    out::all(report).map_err(Failed::Output)
}

fn said(path: &Path) -> Result<(), Failed> {
    for part in [&b"hwreport: wrote "[..], path.bytes(), b"\n"] {
        out::all(part).map_err(Failed::Output)?;
    }
    Ok(())
}

/// The file written under the first free name, made new so no file is
/// overwritten, and kept on the disk when the boot has one; a boot that
/// keeps nothing still has it until restart.
fn store(ext: &[u8], bytes: &[u8]) -> Result<Path, Failed> {
    let pid = mk_getpid();
    let path = free(GIT_SHA, ext, |p| vfs::write_new(pid, p, bytes)).map_err(|e| {
        Failed::Save(match e {
            NoPath::Full => SaveFailed::Full,
            NoPath::Store(e) => SaveFailed::Write(e),
        })
    })?;
    let _ = vfs::persist(pid, path.bytes());
    Ok(path)
}
