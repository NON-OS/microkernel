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

fn resolve_public_key() -> [u8; 32] {
    if let Ok(path) = env::var("NONOS_TRUST_ANCHOR_PUBKEY") {
        if !path.trim().is_empty() {
            println!("cargo:rerun-if-changed={}", path);
            let data = fs::read(&path).unwrap_or_else(|e| {
                panic!("FATAL: cannot read trust anchor public key at {}: {}", path, e)
            });
            if data.len() != 32 {
                panic!("trust anchor public key must be 32 bytes, got {}", data.len());
            }
            return data[..32].try_into().expect("pubkey length");
        }
    }
    let signing_key_path = resolve_signing_key_path();
    println!("cargo:rerun-if-changed={}", signing_key_path);
    let key_data = fs::read(&signing_key_path).unwrap_or_else(|e| {
        panic!("FATAL: Cannot read signing key at {}: {}", signing_key_path, e)
    });
    if key_data.len() < 32 {
        panic!("Signing key must be at least 32 bytes, got {}", key_data.len());
    }
    let seed: [u8; 32] = key_data[..32].try_into().expect("seed length");
    derive_ed25519_public_key(&seed)
}

fn resolve_mldsa65_public_key() -> [u8; 1952] {
    let path = match env::var("NONOS_MLDSA65_PUBKEY") {
        Ok(path) if !path.trim().is_empty() => path,
        _ if production_mode() => panic!("production bootloader requires NONOS_MLDSA65_PUBKEY"),
        _ => String::from(".keys/kernel_mldsa65.pub"),
    };
    println!("cargo:rerun-if-changed={}", path);
    let data = fs::read(&path)
        .unwrap_or_else(|e| panic!("cannot read ML-DSA-65 public key at {}: {}", path, e));
    parse_mldsa65_public_key(&data)
}

fn parse_mldsa65_public_key(data: &[u8]) -> [u8; 1952] {
    if data.len() != 1963 || &data[..8] != b"NONOSPK1" {
        panic!("ML-DSA-65 public key file has invalid envelope");
    }
    if data[8] != 0x03 {
        panic!("ML-DSA-65 public key file has wrong algorithm");
    }
    let len = u16::from_be_bytes([data[9], data[10]]) as usize;
    if len != 1952 {
        panic!("ML-DSA-65 public key length must be 1952 bytes");
    }
    data[11..1963].try_into().expect("mldsa65 pubkey length")
}
