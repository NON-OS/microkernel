// NONOS Operating System (AGPL-3.0-or-later)
//! The files of a program for start_tests.rs, in a directory of their own.

use std::path::PathBuf;

/// A directory of its own for one test, removed after it.
pub struct Dir(pub PathBuf);

impl Dir {
    /// `prog.elf`, or `prog` alone with `bare`, and with `signed` the three
    /// files of a signed program beside it.
    pub fn new(name: &str, bare: bool, signed: bool) -> Dir {
        let dir = std::env::temp_dir().join(format!("std-start-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(if bare { "prog" } else { "prog.elf" }), b"image").unwrap();
        for ext in ["nonos_id_cert.bin", "manifest.bin", "zk_trailer.bin"].iter().filter(|_| signed)
        {
            std::fs::write(dir.join(format!("prog.{ext}")), ext.as_bytes()).unwrap();
        }
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
