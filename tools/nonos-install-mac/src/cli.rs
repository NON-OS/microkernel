// NONOS Operating System (AGPL-3.0-or-later)
//! The commands of What main.rs share on the real Mac: the value of a flag, a release
//! file fetched or read, the keys boot.bin is checked against, and the
//! local time. Not compiled into the tests, which drive the flows through a
//! recorded Mac.

use crate::mac::{Mac, System};
use crate::verify;

pub fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].as_str())
}

/// `name` from a release: fetched with curl over HTTPS, or read from a
/// directory. Nothing fetched is trusted before `verify::check`.
pub fn fetch(mac: &mut System, from: &str, name: &str) -> Option<Vec<u8>> {
    if from.starts_with("https://") {
        let url = format!("{}/{name}", from.trim_end_matches('/'));
        let r = mac.run(
            "curl",
            &["--fail", "--silent", "--show-error", "--location", "--proto", "=https", &url],
        );
        r.ok.then_some(r.out)
    } else if from.contains("://") {
        mac.log("a release is fetched over https only");
        None
    } else {
        let path = std::path::Path::new(from).join(name);
        let read = std::fs::read(&path).ok();
        mac.log(&format!(
            "read {}: {}",
            path.display(),
            if read.is_some() { "ok" } else { "failed" }
        ));
        read
    }
}

/// The keys boot.bin is checked against: the release keys, or in a
/// development build given `--dev-trust <dir>`, those of that directory.
pub fn choose_trust(mac: &mut System, args: &[String]) -> verify::Trust {
    #[cfg(feature = "dev-trust")]
    {
        eprintln!("{}", crate::dev_trust::BANNER);
        mac.log("DEVELOPMENT BUILD");
        if let Some(dir) = value(args, "--dev-trust") {
            match crate::dev_trust::load(dir) {
                Ok(t) => return t,
                Err(why) => {
                    mac.log(&format!("--dev-trust: {why}"));
                    std::process::exit(2);
                }
            }
        }
    }
    #[cfg(not(feature = "dev-trust"))]
    if args.iter().any(|a| a == "--dev-trust") {
        mac.log(
            "this build trusts the release keys alone; --dev-trust is in development builds only",
        );
        std::process::exit(2);
    }
    verify::release_trust()
}

/// Now, in the local time of the Mac (disks.rs `local_seconds`): Time Machine
/// names its backups by local wall-clock time.
#[cfg(feature = "partition")]
pub fn local_now() -> Option<u64> {
    let utc = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let t = libc::time_t::try_from(utc).ok()?;
    // SAFETY: an all-zero tm is a valid value for localtime_r to fill.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: `t` and `tm` are live locals; localtime_r is reentrant and
    // writes only `tm`, returning null on failure, which is checked.
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    Some(crate::disks::local_seconds(utc, tm.tm_gmtoff))
}
