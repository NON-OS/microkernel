// NONOS Operating System (AGPL-3.0-or-later)
//! The corpus on disk, as tools/acpi_corpus writes it: manifest.tsv, and
//! each table at <hwid>/<SIG>.<n>.table. A table whose size is not the one the
//! manifest names is an error with its path, never replayed as given.

use std::fs;
use std::path::{Path, PathBuf};

pub struct Table {
    pub sig: String,
    pub n: u32,
    pub bytes: Vec<u8>,
}

pub struct Machine {
    pub name: String,
    pub hwid: String,
    pub tables: Vec<Table>,
}

#[derive(Debug)]
pub enum CorpusError {
    NoManifest(PathBuf),
    BadLine(usize),
    Unreadable(PathBuf),
    SizeDiffers(PathBuf),
}

pub fn read(dir: &Path) -> Result<Vec<Machine>, CorpusError> {
    let manifest = dir.join("manifest.tsv");
    let text = fs::read_to_string(&manifest).map_err(|_| CorpusError::NoManifest(manifest))?;
    let mut machines: Vec<Machine> = Vec::new();
    for (i, line) in text.lines().enumerate().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        let [name, hwid, sig, n, size, _, _] = cols[..] else { return Err(CorpusError::BadLine(i + 1)) };
        let n: u32 = n.parse().map_err(|_| CorpusError::BadLine(i + 1))?;
        let size: usize = size.parse().map_err(|_| CorpusError::BadLine(i + 1))?;
        let path = dir.join(hwid).join(format!("{sig}.{n}.table"));
        let bytes = fs::read(&path).map_err(|_| CorpusError::Unreadable(path.clone()))?;
        if bytes.len() != size {
            return Err(CorpusError::SizeDiffers(path));
        }
        if machines.last().map(|m| m.name.as_str()) != Some(name) {
            machines.push(Machine { name: name.to_string(), hwid: hwid.to_string(), tables: Vec::new() });
        }
        if let Some(m) = machines.last_mut() {
            m.tables.push(Table { sig: sig.to_string(), n, bytes });
        }
    }
    Ok(machines)
}
