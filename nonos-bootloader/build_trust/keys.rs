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

// The keys file: the loader's public keys and the Ed25519 key's id.
fn generate_keys() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest_path = Path::new(&out_dir).join("keys_generated.rs");

    let public_key = resolve_public_key();
    let mldsa65_key = resolve_mldsa65_public_key();
    let key_id = compute_key_id(&public_key);

    let fingerprint = format!(
        "{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        key_id[0], key_id[1], key_id[2], key_id[3], key_id[4], key_id[5], key_id[6], key_id[7]
    );

    let build_timestamp = build_timestamp_secs();

    let mut file = fs::File::create(&dest_path).expect("Cannot create keys_generated.rs");

    write_key_bytes(&mut file, "pub const NONOS_PUBLIC_KEY: [u8; 32]", &public_key);
    writeln!(file, "#[allow(dead_code)]").unwrap();
    write_key_bytes(&mut file, "pub const NONOS_MLDSA65_PUBLIC_KEY: [u8; 1952]", &mldsa65_key);
    write_key_bytes(&mut file, "pub const NONOS_KEY_ID: [u8; 32]", &key_id);

    for path in [PUBLISHED_ED25519, PUBLISHED_MLDSA65] {
        println!("cargo:rerun-if-changed={path}");
    }
    let published = fs::read(PUBLISHED_ED25519).ok().zip(fs::read(PUBLISHED_MLDSA65).ok());
    let release = is_release_key(&public_key, &mldsa65_key, published);
    writeln!(file, "#[allow(dead_code)]").unwrap();
    writeln!(file, "pub const KERNEL_KEY_IS_RELEASE: Option<bool> = {release:?};").unwrap();

    writeln!(file, "pub const KEY_FINGERPRINT: &str = \"{}\";", fingerprint).unwrap();
    writeln!(file, "pub const BUILD_TIMESTAMP: u64 = {};", build_timestamp).unwrap();

    println!("cargo:rustc-env=NONOS_KEY_FINGERPRINT={}", fingerprint);
    eprintln!("NONOS key fingerprint: {}", fingerprint);
}

// One public constant as a byte array, eight bytes to a line.
fn write_key_bytes(file: &mut fs::File, decl: &str, bytes: &[u8]) {
    let last = bytes.len() - 1;
    writeln!(file, "{decl} = [").unwrap();
    write!(file, "    ").unwrap();
    for (i, byte) in bytes.iter().enumerate() {
        write!(file, "0x{:02x}", byte).unwrap();
        if i < last {
            write!(file, ", ").unwrap();
        }
        if (i + 1) % 8 == 0 && i < last {
            writeln!(file).unwrap();
            write!(file, "    ").unwrap();
        }
    }
    writeln!(file, "\n];").unwrap();
}
