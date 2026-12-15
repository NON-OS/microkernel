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

//! Which program a Command names, and the form MkProcSpawn is asked in.

use super::calls::errno;
use super::form::{self, Form};
use super::request;
use super::search::search;
use crate::ffi::OsStr;
use crate::io;
use crate::path::{Path, PathBuf};
use crate::sys::pal::local_spawn;

/// What the spawn request carries for one program.
pub(super) struct Program {
    pub elf: Vec<u8>,
    pub cert: Vec<u8>,
    pub manifest: Vec<u8>,
    pub trailer: Vec<u8>,
    pub requested: u64,
    pub tool: bool,
}

/// The store path the files of the program share, without `.elf`. A name with a
/// `/` is a path; a bare name is looked for in `path`, the PATH the child
/// will see, and else is /capsules/<name>. A program named by its image
/// (/capsules/<name>.elf, as current_exe names it) is the same program.
pub(super) fn base(program: &OsStr, path: Option<&OsStr>) -> PathBuf {
    let p = Path::new(program);
    let p = if p.extension().is_some_and(|e| e == "elf") { &p.with_extension("") } else { p };
    let p = if p.components().count() > 1 || p.is_absolute() {
        p.to_path_buf()
    } else {
        let is_file = |at: &[u8]| {
            // SAFETY: `at` is a PATH entry split at an ASCII ':', an ASCII
            // '/', the encoded bytes of the name and ASCII ".elf": encoded
            // bytes joined at ASCII, as from_encoded_bytes_unchecked asks.
            let at = unsafe { OsStr::from_encoded_bytes_unchecked(at) };
            crate::fs::metadata(at).is_ok_and(|m| m.is_file())
        };
        let name = p.as_os_str().as_encoded_bytes();
        match path.and_then(|path| search(name, path.as_encoded_bytes(), is_file)) {
            // SAFETY: as for `is_file`, search joins encoded bytes at ASCII.
            Some(found) => PathBuf::from(unsafe { OsStr::from_encoded_bytes_unchecked(&found) }),
            None => Path::new("/capsules").join(p),
        }
    };
    crate::sys::pal::cwd::absolute(&p)
}

/// The file root of a local build or a tool child, sent in place of a
/// manifest: NONOS_FILE_ROOT as the child will see it (`named`), or else its
/// working directory. The kernel refuses one outside the root it allows.
pub(super) fn file_root(named: Option<&OsStr>, cwd: Option<&Path>) -> Vec<u8> {
    let dir = match (named, cwd) {
        (Some(v), _) => crate::sys::pal::cwd::absolute(Path::new(v)),
        (None, Some(dir)) => crate::sys::pal::cwd::absolute(dir),
        (None, None) => crate::sys::pal::cwd::get(),
    };
    dir.into_os_string().into_encoded_bytes()
}

/// The program at `base` in its form. A signed program carries its
/// certificate, manifest and trailer beside it, none of them empty, as the
/// C library reads them; an image is measured before MkLocalSign is asked. One with no certificate
/// takes the form of nonos/form.rs: the tool form, `file_root` as the root
/// and the local ceiling held as caps; the local form, `file_root` in place
/// of a manifest and the tag of MkLocalSign; or the copy form, which the
/// kernel starts only as the program of this process byte for byte (A1.1).
pub(super) fn read(base: &Path, file_root: impl FnOnce() -> Vec<u8>) -> io::Result<Program> {
    let read = |ext: &str| -> io::Result<Vec<u8>> {
        let mut p = base.as_os_str().to_owned();
        p.push(ext);
        crate::fs::read(&p)
    };
    match read(".nonos_id_cert.bin") {
        Ok(cert) => {
            let (elf, manifest) = (read(".elf")?, read(".manifest.bin")?);
            let trailer = read(".zk_trailer.bin")?;
            if [&elf, &cert, &manifest, &trailer].iter().any(|f| f.is_empty()) {
                return Err(errno(request::ENOEXEC, "a file of the signed program is empty"));
            }
            return Ok(Program { elf, cert, manifest, trailer, requested: 0, tool: false });
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let form = form::unsigned(
        || local_spawn::holds(local_spawn::IPC),
        local_spawn::file_root_asked,
        || local_spawn::holds(local_spawn::LOCAL_SIGN),
    )
    .map_err(|rc| errno(rc, "MkFileRoot refused this process"))?;
    let elf = match read(".elf") {
        Ok(elf) => elf,
        Err(e) if e.kind() == io::ErrorKind::NotFound => crate::fs::read(base)?,
        Err(e) => return Err(e),
    };
    request::lengths([elf.len(), 0, 0, 0, 0]).map_err(|rc| errno(rc, request::unsent(rc)))?;
    let (none, caps) = (Vec::new, local_spawn::caps);
    let (manifest, trailer, requested) = match form {
        Form::Tool => (file_root(), none(), caps()),
        Form::Copy => (none(), none(), 0),
        Form::Local => {
            let (caps, refused) = (caps(), |rc| errno(rc, "MkLocalSign refused the program"));
            (file_root(), local_spawn::tag(&elf, caps).map_err(refused)?, caps)
        }
    };
    Ok(Program { elf, cert: none(), manifest, trailer, requested, tool: form == Form::Tool })
}
