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
//! The file of a fitted model, written where a host puts it for engine.tide:
//! named `tide-fitted-<digest>` after the digest of the model it fits,
//! which is SHA-256 of the file of the model (the first part of a split model, which
//! holds its metadata), as the catalogue names it.

use nonos_hash::Sha256;
use std::io::Read;
use std::path::{Path, PathBuf};
use tide_engine::tide::Fitted;

fn model_sha256(model: &Path) -> Result<[u8; 32], String> {
    let said = |e: std::io::Error| format!("{}: {e}", model.display());
    let mut f = std::fs::File::open(model).map_err(said)?;
    let (mut h, mut buf) = (Sha256::new(), vec![0u8; 4 << 20]);
    loop {
        match f.read(&mut buf).map_err(said)? {
            0 => return Ok(h.finalize()),
            n => h.update(&buf[..n]),
        }
    }
}

/// The volume file name of `fitted` as a fit of the model at `model`.
pub fn name(model: &Path, fitted: &Fitted) -> Result<String, String> {
    let digest = fitted.digest(&model_sha256(model)?);
    Ok(digest.iter().fold(String::from("tide-fitted-"), |s, b| s + &format!("{b:02x}")))
}

/// Writes `fitted` into `dir` under its name and returns the path.
pub fn write(model: &Path, fitted: &Fitted, dir: &Path) -> Result<PathBuf, String> {
    let path = dir.join(name(model, fitted)?);
    std::fs::write(&path, fitted.to_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_reads_back_under_the_digest_of_its_model() {
        let dir = std::env::temp_dir().join(format!("tide-fitted-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"a model's bytes").unwrap();
        let fitted = Fitted { keep: vec![vec![0, 2], Vec::new()] };
        let path = write(&model, &fitted, &dir).unwrap();
        let digest = fitted.digest(&nonos_hash::sha256(b"a model's bytes"));
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(path.file_name().unwrap().to_str().unwrap(), format!("tide-fitted-{hex}"));
        let back = std::fs::read(&path).unwrap();
        let named = Fitted::named(&back, 2, 4, &nonos_hash::sha256(b"a model's bytes"), &digest);
        assert_eq!(named, Ok(fitted));
        assert!(write(&dir.join("absent"), &Fitted { keep: Vec::new() }, &dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
