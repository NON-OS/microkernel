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
//! named `tide-fitted-<digest>`, the SHA-256 of the file, for the model whose
//! digest is SHA-256 of the file of the model (the first part of a split model,
//! which holds its metadata), as the catalogue names it. A host lays it on
//! the disk plan beside the model (tools/nonos-data-plan.py --import).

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

/// Writes `fitted`, a fit of the model at `model` whose layers have
/// `experts` experts, into `dir` under its name, and returns the path.
pub fn write(model: &Path, fitted: &Fitted, experts: usize, dir: &Path) -> Result<PathBuf, String> {
    let file = fitted.file(&model_sha256(model)?, experts).map_err(|e| format!("{e:?}"))?;
    let name = nonos_hash::sha256(&file)
        .iter()
        .fold(String::from("tide-fitted-"), |s, b| s + &format!("{b:02x}"));
    let path = dir.join(name);
    std::fs::write(&path, &file).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_reads_back_under_its_own_digest() {
        let dir = std::env::temp_dir().join(format!("tide-fitted-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"a model's bytes").unwrap();
        let sha = nonos_hash::sha256(b"a model's bytes");
        let fitted = Fitted { keep: vec![vec![0, 2], Vec::new()] };
        let path = write(&model, &fitted, 4, &dir).unwrap();
        let digest = fitted.digest(&sha, 4).unwrap();
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(path.file_name().unwrap().to_str().unwrap(), format!("tide-fitted-{hex}"));
        let back = std::fs::read(&path).unwrap();
        assert_eq!(Fitted::named(&back, 2, 4, &sha, &digest), Ok(fitted));
        assert!(write(&dir.join("absent"), &Fitted { keep: Vec::new() }, 4, &dir).is_err());
        let past = Fitted { keep: vec![vec![4]] };
        assert!(write(&model, &past, 4, &dir).is_err(), "an expert the model lacks");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
