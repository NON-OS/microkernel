// NONOS pal os: real process exit (mk_exit) and pid (mk_getpid), the
// working directory std keeps (cwd.rs), PATH-style lists split and joined on
// ':', the store's /tmp as temp_dir, and the executable's store path from
// argument zero.
use crate::ffi::{OsStr, OsString};
use crate::path::{self, PathBuf};
use crate::{fmt, io};

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const N_MK_EXIT: i64 = tag4(b"MEXT");
const N_MK_GETPID: i64 = tag4(b"MGPD");

pub fn getcwd() -> io::Result<PathBuf> {
    Ok(super::cwd::get())
}

pub fn chdir(p: &path::Path) -> io::Result<()> {
    let dir = super::cwd::absolute(p);
    if !crate::fs::metadata(&dir)?.is_dir() {
        return Err(io::const_error!(io::ErrorKind::NotADirectory, "not a directory"));
    }
    super::cwd::set(dir);
    Ok(())
}

pub struct SplitPaths<'a> {
    rest: Option<&'a [u8]>,
}

pub fn split_paths(unparsed: &OsStr) -> SplitPaths<'_> {
    SplitPaths { rest: Some(unparsed.as_encoded_bytes()) }
}

impl<'a> Iterator for SplitPaths<'a> {
    type Item = PathBuf;
    fn next(&mut self) -> Option<PathBuf> {
        let rest = self.rest?;
        let (part, tail) = match rest.iter().position(|&b| b == b':') {
            Some(i) => (&rest[..i], Some(&rest[i + 1..])),
            None => (rest, None),
        };
        self.rest = tail;
        // SAFETY: split on an ASCII byte of bytes that came from an OsStr.
        Some(PathBuf::from(unsafe { OsStr::from_encoded_bytes_unchecked(part) }))
    }
}

#[derive(Debug)]
pub struct JoinPathsError;

pub fn join_paths<I, T>(paths: I) -> Result<OsString, JoinPathsError>
where
    I: Iterator<Item = T>,
    T: AsRef<OsStr>,
{
    let mut joined = OsString::new();
    for (i, path) in paths.enumerate() {
        let path = path.as_ref();
        if path.as_encoded_bytes().contains(&b':') {
            return Err(JoinPathsError);
        }
        if i > 0 {
            joined.push(":");
        }
        joined.push(path);
    }
    Ok(joined)
}

impl fmt::Display for JoinPathsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        "path segment contains separator `:`".fmt(f)
    }
}

impl crate::error::Error for JoinPathsError {}

// The program's image in the store. NONOS has no call naming a process's own
// image, so this is argument zero as the kernel delivered it: a bare capsule
// name (a boot start, or Command with a name) is /capsules/<name>.elf, and a
// path names its .elf beside it. Whoever spawned the process chose that
// argument, as on any platform where current_exe reads argv[0]; the result is
// checked to exist, and NotFound says so when it does not.
pub fn current_exe() -> io::Result<PathBuf> {
    let Some(arg0) = crate::sys::args::args().next() else {
        return Err(io::const_error!(io::ErrorKind::NotFound, "no argument zero to name the program"));
    };
    let arg0 = PathBuf::from(arg0);
    let mut exe = if arg0.components().count() > 1 || arg0.is_absolute() {
        crate::sys::pal::cwd::absolute(&arg0)
    } else {
        PathBuf::from("/capsules").join(&arg0)
    };
    if exe.extension().is_none_or(|e| e != "elf") {
        let mut name = exe.into_os_string();
        name.push(".elf");
        exe = PathBuf::from(name);
    }
    match crate::fs::metadata(&exe) {
        Ok(_) => Ok(exe),
        Err(_) => Err(io::const_error!(io::ErrorKind::NotFound, "argument zero names no program in the store")),
    }
}

pub fn temp_dir() -> PathBuf {
    PathBuf::from("/tmp")
}

pub fn home_dir() -> Option<PathBuf> {
    None
}

pub fn exit(code: i32) -> ! {
    crate::sys::pal::trap::trap_exit(N_MK_EXIT, code as u64);
}

pub fn getpid() -> u32 {
    let r: i64;
    unsafe {
        r = crate::sys::pal::trap::trap(N_MK_GETPID, 0, 0, 0, 0, 0, 0);
    }
    if r < 0 { 0 } else { r as u32 }
}
